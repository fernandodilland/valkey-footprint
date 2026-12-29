//! Starts a real server and talks to it with a minimal client.
use std::{
    env,
    fmt::Write as _,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::Duration,
};

/// A reply, with nested arrays flattened into text.
#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    Text(String),
    Error(String),
}

pub struct Server {
    process: Child,
    connection: Client,
}

pub struct Client(BufReader<TcpStream>);

impl Server {
    /// Runs `$VALKEY_SERVER`, or `valkey-server` if it is not set.
    pub fn start() -> Self {
        let program = env::var("VALKEY_SERVER").unwrap_or_else(|_| "valkey-server".into());
        // Another program can take the free port first. The server then exits, and
        // it is started again on a different one.
        for _ in 0..5 {
            let address = TcpListener::bind("127.0.0.1:0")
                .unwrap()
                .local_addr()
                .unwrap();
            let mut process = Command::new(&program)
                .args(["--bind", "127.0.0.1", "--save", "", "--port"])
                .arg(address.port().to_string())
                .stdout(Stdio::null())
                .spawn()
                .unwrap_or_else(|error| panic!("cannot run {program}: {error}"));
            for _ in 0..200 {
                sleep(Duration::from_millis(25));
                if process.try_wait().unwrap().is_some() {
                    break;
                }
                if let Ok(stream) = TcpStream::connect(address) {
                    return Self {
                        process,
                        connection: Client(BufReader::new(stream)),
                    };
                }
            }
            let _ = process.kill();
            let _ = process.wait();
        }
        panic!("{program} did not start");
    }

    pub fn url(&self) -> String {
        format!(
            "redis://{}/",
            self.connection.0.get_ref().peer_addr().unwrap()
        )
    }

    pub fn send(&mut self, args: &[&str]) -> Reply {
        self.connection.send(args)
    }
}

impl Client {
    pub fn next_line(&mut self) -> String {
        let mut line = String::new();
        self.0.read_line(&mut line).unwrap();
        line
    }

    pub fn send(&mut self, args: &[&str]) -> Reply {
        let mut request = format!("*{}\r\n", args.len());
        for a in args {
            write!(request, "${}\r\n{a}\r\n", a.len()).unwrap();
        }
        self.0.get_mut().write_all(request.as_bytes()).unwrap();
        self.receive()
    }

    fn receive(&mut self) -> Reply {
        let line = self.next_line();
        let (kind, rest) = line.trim_end().split_at(1);
        let length = rest.parse::<usize>().unwrap_or(0);
        match kind {
            "-" => Reply::Error(rest.into()),
            "$" if rest != "-1" => {
                let mut data = vec![0; length + 2];
                self.0.read_exact(&mut data).unwrap();
                data.truncate(length);
                Reply::Text(String::from_utf8_lossy(&data).into_owned())
            }
            "*" => {
                let items: Vec<_> = (0..length)
                    .map(|_| match self.receive() {
                        Reply::Text(text) | Reply::Error(text) => text,
                    })
                    .collect();
                Reply::Text(items.join(" "))
            }
            _ => Reply::Text(rest.into()),
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
