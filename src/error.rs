use actix_web::{error::ResponseError, http::StatusCode, HttpResponse};
use core::marker::{Send, Sync};
use core::result;
use std::fmt::{self, Display, Formatter};

impl<E: std::error::Error + Send + Sync + 'static> ErrorExt for E {
    fn status(self, status_code: StatusCode) -> Error {
        Error {
            status_code,
            error: self.into(),
        }
    }

    fn context<C: Display + Send + Sync + 'static>(self, context: C) -> Error {
        Error {
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
            error: anyhow::Error::new(self).context(context),
        }
    }
}

impl<E: std::error::Error + Send + Sync + 'static> From<E> for Error {
    fn from(error: E) -> Self {
        Self {
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
            error: anyhow::Error::new(error),
        }
    }
}
pub trait ErrorExt {
    fn status(self, status_code: StatusCode) -> Error;
    fn context<C: Display + Send + Sync + 'static>(self, context: C) -> Error;
}

pub trait ResultExt<T> {
    fn status(self, status_code: StatusCode) -> result::Result<T, Error>;
    fn context<C: Display + Send + Sync + 'static>(self, context: C) -> result::Result<T, Error>;
}

pub trait ConcreteResultExt<T> {
    fn status(self, status_code: StatusCode) -> result::Result<T, Error>;
    fn context<C: Display + Send + Sync + 'static>(self, context: C) -> result::Result<T, Error>;
}

impl<T> ConcreteResultExt<T> for result::Result<T, anyhow::Error> {
    fn status(self, status_code: StatusCode) -> result::Result<T, Error> {
        self.map_err(|error| Error { status_code, error })
    }

    fn context<C: Display + Send + Sync + 'static>(self, context: C) -> result::Result<T, Error> {
        self.map_err(|error| Error {
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
            error: error.context(context),
        })
    }
}

impl<T> ConcreteResultExt<T> for result::Result<T, Error> {
    fn status(self, status_code: StatusCode) -> result::Result<T, Error> {
        self.map_err(|mut error| {
            error.status_code = status_code;
            error
        })
    }

    fn context<C: Display + Send + Sync + 'static>(self, context: C) -> result::Result<T, Error> {
        self.map_err(|mut error| {
            error.error = error.error.context(context);
            error
        })
    }
}

impl<T, E: std::error::Error + Send + Sync + 'static> ResultExt<T> for result::Result<T, E> {
    fn status(self, status_code: StatusCode) -> result::Result<T, Error> {
        self.map_err(|err| err.status(status_code))
    }

    fn context<C: Display + Send + Sync + 'static>(self, context: C) -> result::Result<T, Error> {
        self.map_err(|err| err.context(context))
    }
}

#[derive(Debug)]
pub struct Error {
    status_code: StatusCode,
    error: anyhow::Error,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> result::Result<(), fmt::Error> {
        write!(f, "{}: {}", self.status_code, self.error)
    }
}

impl ResponseError for Error {
    fn status_code(&self) -> StatusCode {
        self.status_code
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).body(self.to_string())
    }
}

pub mod prelude {
    pub use super::{ConcreteResultExt, ErrorExt, ResultExt};
}

pub type Result<T> = result::Result<T, Error>;
