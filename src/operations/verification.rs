use std::path::Path;

use super::{error::OperationError, model::SignatureVerification};

#[cfg(windows)]
pub fn verify_authenticode(
    path: &Path,
    expected_common_name: Option<&str>,
    expected_organization: Option<&str>,
) -> Result<SignatureVerification, OperationError> {
    use verifysign::{CodeSignVerifier, Revocation, VerifyPolicy};

    let verifier = CodeSignVerifier::new(
        VerifyPolicy::new()
            .revocation(Revocation::Chain)
            .allow_network(true),
    )
    .map_err(|_| OperationError::RevocationCheckFailed)?;
    let signature = verifier.verify_file(path).map_err(|error| {
        match error {
            verifysign::Error::Unsigned => OperationError::SignatureMissing,
            _ => OperationError::SignatureInvalid,
        }
    })?;
    let subject = signature.subject_name();
    let common_name = subject.common_name.clone();
    let organization = subject.organization.clone();
    let country = subject.country.clone();

    if expected_common_name.is_some_and(|expected| common_name.as_deref() != Some(expected))
        || expected_organization.is_some_and(|expected| organization.as_deref() != Some(expected))
    {
        return Err(OperationError::SignerMismatch);
    }

    Ok(SignatureVerification {
        verified: true,
        common_name,
        organization,
        country,
        sha256_thumbprint: Some(signature.sha256_thumbprint().to_string()),
        revocation_checked: true,
        detail: "Windows WinTrust signature and certificate-chain revocation checks passed.".to_owned(),
    })
}

#[cfg(not(windows))]
pub fn verify_authenticode(
    _path: &Path,
    _expected_common_name: Option<&str>,
    _expected_organization: Option<&str>,
) -> Result<SignatureVerification, OperationError> {
    Err(OperationError::SignatureInvalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_windows_signature_verification_fails_closed() {
        #[cfg(not(windows))]
        assert_eq!(
            verify_authenticode(Path::new("fixture.exe"), None, None).unwrap_err(),
            OperationError::SignatureInvalid
        );
    }
}
