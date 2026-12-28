# rust-port-scanner

A small multi-threaded TCP port scanner for the command line, written in Rust.

Give it an IP address and it tries to connect to every port from 1 to 65535,
then lists the ones that accepted a connection. I built it to get hands-on
practice with threads and channels in Rust.

> Only scan machines that you own or have permission to test.

## Requirements

A Rust toolchain that supports the 2024 edition (Rust 1.85 or newer).

## Usage

```bash
# scan with the default 4 threads
cargo run --release -- 127.0.0.1

# choose the number of threads
cargo run --release -- -j 500 127.0.0.1

# show help
cargo run --release -- -h
```

Both IPv4 and IPv6 addresses work. Host names are not supported.

A dot is printed each time an open port is found. When the scan finishes, the
open ports are listed in order:

```text
..
22 is open
8080 is open
```

## How it works

The ports are split between the threads. With `n` threads, each one starts at a
different port and then checks every `n`th port. Open ports are sent back to the
main thread over a channel, sorted and printed.

| File | Contents |
|---|---|
| `src/main.rs` | Starts the threads and prints the results |
| `src/args.rs` | Command-line argument parsing |
| `src/error.rs` | Argument errors and their messages |
| `src/scanner.rs` | The scanning loop |

## Limitations

- There is no connection timeout. If a firewall silently drops packets, a scan of
  a remote machine can take a very long time.
- TCP only.

## License

[MIT](LICENSE)
