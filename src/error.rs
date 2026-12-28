use std::fmt;

pub enum ArgError {
    NotEnough,
    TooMany,
    InvalidIp,
    InvalidThreads,
    InvalidSyntax,
    Help,
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            ArgError::NotEnough => "not enough arguments",
            ArgError::TooMany => "too many arguments",
            ArgError::InvalidIp => "not a valid IP address",
            ArgError::InvalidThreads => "invalid thread count",
            ArgError::Help => "help requested",
            ArgError::InvalidSyntax => "invalid syntax",
        };
        write!(f, "{message}")
    }
}
