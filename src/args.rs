use std::{net::IpAddr, str::FromStr};

use crate::error::ArgError;

pub struct Arguments {
    pub ipaddr: IpAddr,
    pub threads: u16,
}

impl Arguments {
    pub fn new(args: &[String]) -> Result<Arguments, ArgError> {
        if args.len() < 2 {
            return Err(ArgError::NotEnough);
        } else if args.len() > 4 {
            return Err(ArgError::TooMany);
        }
        let f = args[1].clone();
        if let Ok(ipaddr) = IpAddr::from_str(&f) {
            Ok(Arguments { ipaddr, threads: 4 })
        } else {
            let flag = args[1].clone();
            if (flag.contains("-h") || flag.contains("-help")) && args.len() == 2 {
                println!(
                    "Usage: -j to select how many threads you want
                \r\n      -h or -help to show this help message"
                );
                Err(ArgError::Help)
            } else if flag.contains("-h") || flag.contains("--help") {
                Err(ArgError::TooMany)
            } else if flag.contains("-j") && args.len() == 4 {
                let ipaddr = match IpAddr::from_str(&args[3]) {
                    Ok(s) => s,
                    Err(_) => return Err(ArgError::InvalidIp),
                };

                let threads = match args[2].parse::<u16>() {
                    Ok(s) => s,
                    Err(_) => return Err(ArgError::InvalidThreads),
                };

                if threads == 0 {
                    return Err(ArgError::InvalidThreads);
                }

                Ok(Arguments { ipaddr, threads })
            } else {
                Err(ArgError::InvalidSyntax)
            }
        }
    }
}
