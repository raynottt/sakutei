use std::{
    io::Read,
    thread,
    time::Duration,
};

use reqwest::{
    blocking::{Client, Response},
    header::{ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED, LOCATION, USER_AGENT},
    redirect::Policy,
    StatusCode, Url,
};

use super::error::IntegrationError;

const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
const MAX_REDIRECTS: usize = 3;
const MAX_ATTEMPTS: usize = 2;
const ALLOWED_HOSTS: [&str; 2] = ["api.github.com", "raw.githubusercontent.com"];

#[derive(Clone, Debug, Default)]
pub struct HttpValidators {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Clone, Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
    pub validators: HttpValidators,
}

pub trait HttpTransport: Send + Sync {
    fn get(
        &self,
        url: &str,
        validators: &HttpValidators,
    ) -> Result<HttpResponse, IntegrationError>;
}

#[derive(Clone)]
pub struct ReqwestTransport {
    client: Client,
}

impl ReqwestTransport {
    pub fn new() -> Result<Self, IntegrationError> {
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(4))
            .timeout(Duration::from_secs(10))
            .redirect(Policy::none())
            .build()
            .map_err(|_| IntegrationError::NetworkUnavailable)?;
        Ok(Self { client })
    }

    fn send_one(
        &self,
        mut current: Url,
        original_host: &str,
        validators: &HttpValidators,
    ) -> Result<Response, IntegrationError> {
        let mut redirects = 0usize;
        loop {
            validate_url(&current)?;
            if current.host_str() != Some(original_host) {
                return Err(IntegrationError::HttpError);
            }

            let mut request = self
                .client
                .get(current.clone())
                .header(USER_AGENT, "SAKUTEI-Release-Discovery/1.0")
                .header("Accept", "application/vnd.github+json, application/xml;q=0.9");
            if let Some(etag) = validators.etag.as_deref() {
                request = request.header(IF_NONE_MATCH, etag);
            }
            if let Some(last_modified) = validators.last_modified.as_deref() {
                request = request.header(IF_MODIFIED_SINCE, last_modified);
            }

            let response = request.send().map_err(|error| {
                if error.is_timeout() || error.is_connect() {
                    IntegrationError::NetworkUnavailable
                } else {
                    IntegrationError::HttpError
                }
            })?;

            if !response.status().is_redirection() {
                return Ok(response);
            }

            redirects += 1;
            if redirects > MAX_REDIRECTS {
                return Err(IntegrationError::HttpError);
            }
            let location = response
                .headers()
                .get(LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or(IntegrationError::HttpError)?;
            let next = current
                .join(location)
                .map_err(|_| IntegrationError::HttpError)?;
            validate_url(&next)?;
            if next.host_str() != Some(original_host) {
                return Err(IntegrationError::HttpError);
            }
            current = next;
        }
    }
}

impl HttpTransport for ReqwestTransport {
    fn get(
        &self,
        url: &str,
        validators: &HttpValidators,
    ) -> Result<HttpResponse, IntegrationError> {
        let initial = Url::parse(url).map_err(|_| IntegrationError::UnknownSource)?;
        validate_url(&initial)?;
        let initial_host = initial
            .host_str()
            .ok_or(IntegrationError::UnknownSource)?
            .to_owned();

        for attempt in 0..MAX_ATTEMPTS {
            let response = self.send_one(initial.clone(), &initial_host, validators)?;
            let status = response.status();
            let etag = header_string(&response, ETAG);
            let last_modified = header_string(&response, LAST_MODIFIED);
            let next_validators = HttpValidators {
                etag: etag.or_else(|| validators.etag.clone()),
                last_modified: last_modified.or_else(|| validators.last_modified.clone()),
            };

            if status == StatusCode::NOT_MODIFIED {
                return Ok(HttpResponse {
                    status: status.as_u16(),
                    body: Vec::new(),
                    validators: next_validators,
                });
            }
            if status.is_server_error() && attempt + 1 < MAX_ATTEMPTS {
                thread::sleep(Duration::from_millis(250));
                continue;
            }
            classify_http_status(status)?;

            let mut bytes = Vec::new();
            response
                .take((MAX_RESPONSE_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| IntegrationError::NetworkUnavailable)?;
            if bytes.len() > MAX_RESPONSE_BYTES {
                return Err(IntegrationError::HttpError);
            }

            return Ok(HttpResponse {
                status: status.as_u16(),
                body: bytes,
                validators: next_validators,
            });
        }

        Err(IntegrationError::HttpError)
    }
}

fn classify_http_status(status: StatusCode) -> Result<(), IntegrationError> {
    if status == StatusCode::FORBIDDEN || status == StatusCode::TOO_MANY_REQUESTS {
        return Err(IntegrationError::RateLimited);
    }
    if status == StatusCode::NOT_FOUND {
        return Err(IntegrationError::ReleaseNotFound);
    }
    if status == StatusCode::OK || status == StatusCode::NOT_MODIFIED {
        return Ok(());
    }
    Err(IntegrationError::HttpError)
}

fn validate_url(url: &Url) -> Result<(), IntegrationError> {
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || url.port_or_known_default() != Some(443)
        || !url.host_str().is_some_and(|host| ALLOWED_HOSTS.contains(&host))
    {
        return Err(IntegrationError::UnknownSource);
    }
    Ok(())
}

fn header_string(
    response: &Response,
    name: reqwest::header::HeaderName,
) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_allowlisted_hosts_are_accepted() {
        assert!(validate_url(&Url::parse("https://api.github.com/repos/a/b").unwrap()).is_ok());
        assert!(
            validate_url(
                &Url::parse("https://raw.githubusercontent.com/a/b/main/file").unwrap()
            )
            .is_ok()
        );
        assert!(validate_url(&Url::parse("http://api.github.com/repos/a/b").unwrap()).is_err());
        assert!(validate_url(&Url::parse("https://example.com/file").unwrap()).is_err());
        assert!(validate_url(&Url::parse("https://api.github.com.evil.invalid/file").unwrap()).is_err());
    }

    #[test]
    fn nonstandard_https_ports_are_rejected() {
        assert!(
            validate_url(&Url::parse("https://api.github.com:8443/repos/a/b").unwrap())
                .is_err()
        );
    }

    #[test]
    fn user_info_and_fragments_are_rejected() {
        assert!(
            validate_url(&Url::parse("https://user@api.github.com/repos/a/b").unwrap()).is_err()
        );
        assert!(
            validate_url(&Url::parse("https://api.github.com/repos/a/b#fragment").unwrap()).is_err()
        );
    }
    #[test]
    fn forbidden_and_too_many_requests_are_rate_limited() {
        assert_eq!(
            classify_http_status(StatusCode::FORBIDDEN),
            Err(IntegrationError::RateLimited)
        );
        assert_eq!(
            classify_http_status(StatusCode::TOO_MANY_REQUESTS),
            Err(IntegrationError::RateLimited)
        );
        assert_eq!(
            classify_http_status(StatusCode::NOT_FOUND),
            Err(IntegrationError::ReleaseNotFound)
        );
        assert_eq!(
            classify_http_status(StatusCode::SERVICE_UNAVAILABLE),
            Err(IntegrationError::HttpError)
        );
        assert_eq!(classify_http_status(StatusCode::NOT_MODIFIED), Ok(()));
    }


}
