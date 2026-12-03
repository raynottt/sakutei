use super::error::OperationError;

pub struct OperationWorker;

impl OperationWorker {
    pub fn spawn() -> Self {
        Self
    }

    pub fn is_available(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_api_is_constructible_without_starting_installation() {
        assert!(OperationWorker::spawn().is_available());
    }
}
