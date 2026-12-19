//! Turns lib values into the data a window shows

use client::errors::Error;
use crate::window::{ErrorInfo, ErrorKind};

// PUBLIC METHODS //

impl ErrorInfo {

    /// Get the value for no error
    pub fn none() -> Self {
        ErrorInfo {
            kind: ErrorKind::None,
            detail: Default::default(),
        }
    }
}

impl From<Error> for ErrorInfo {

    /// Get the error to show, with its detail when it has one
    fn from(error: Error) -> Self {
        match error {
            Error::NotSignedIn => ErrorInfo {
                kind: ErrorKind::NotSignedIn,
                detail: Default::default(),
            },
            Error::InvalidServerUrl(detail) => ErrorInfo {
                kind: ErrorKind::InvalidServerUrl,
                detail: detail.into(),
            },
            Error::UnsupportedScheme(detail) => ErrorInfo {
                kind: ErrorKind::UnsupportedScheme,
                detail: detail.into(),
            },
            Error::Request(detail) => ErrorInfo {
                kind: ErrorKind::Request,
                detail: detail.into(),
            },
            Error::Server(detail) => ErrorInfo {
                kind: ErrorKind::Server,
                detail: detail.into(),
            },
            Error::Storage(detail) => ErrorInfo {
                kind: ErrorKind::Storage,
                detail: detail.into(),
            },
        }
    }
}
