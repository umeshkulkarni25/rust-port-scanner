use std::{
    io::{self, Write},
    net::{IpAddr, TcpStream},
    sync::mpsc::Sender,
};

const MAX: u16 = 65535;

pub fn scan(tx: Sender<u16>, start_port: u16, addr: IpAddr, num_threads: u16) {
    let mut port: u16 = start_port + 1;

    loop {
        if TcpStream::connect((addr, port)).is_ok() {
            print!(".");
            io::stdout().flush().unwrap();
            tx.send(port).unwrap();
        }

        if (MAX - port) < num_threads {
            break;
        }

        port += num_threads
    }
}
