use std::{env, process, sync::mpsc::channel, thread};

mod args;
mod error;
mod scanner;

use args::Arguments;
use error::ArgError;

fn main() {
    let args: Vec<String> = env::args().collect();
    let program = args[0].clone();
    let arguments = Arguments::new(&args).unwrap_or_else(|err| {
        if matches!(err, ArgError::Help) {
            process::exit(0);
        } else {
            eprintln!("{} problem parsing arguments: {}", program, err);
            process::exit(1);
        }
    });

    let num_threads = arguments.threads;
    let addr = arguments.ipaddr;

    let (tx, rx) = channel();

    for i in 0..num_threads {
        let tx = tx.clone();

        thread::spawn(move || {
            scanner::scan(tx, i, addr, num_threads);
        });
    }

    drop(tx);

    let mut out = vec![];

    for p in rx {
        out.push(p);
    }

    println!();
    out.sort();
    for v in out {
        println!("{} is open", v);
    }
}
