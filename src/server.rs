use crate::http::{Request, Response, StatusCode};
use std::convert::TryFrom;
use std::io::{Read, Write};
use std::net::TcpListener;

pub struct Server {
    addr: String,
}

impl Server {
    pub fn new(addr: String) -> Self {
        Self { addr }
    }

    pub fn run(self) {
        println!("Listening on port: {}", &self.addr[..]);
        let listener = TcpListener::bind(&self.addr).expect("Error: Failed to listen");
        loop {
            match listener.accept() {
                Ok((mut stream, addr)) => {
                    let mut buffer: [u8; 1024] = [0; 1024];
                    match stream.read(&mut buffer) {
                        Ok(n) => {
                            // :? means that we want to use the debugger formatter
                            // read only the amount of information that the buffer reads ..n
                            println!(
                                "Received a request: {}",
                                String::from_utf8_lossy(&buffer[..n])
                            );
                            match Request::try_from(&buffer[..]) {
                                Ok(request) => {
                                    println!("Request: {:?}", request);
                                    let response = Response::new(
                                        StatusCode::Ok,
                                        Some("<h1> IT WORKS!!".to_string()),
                                    );
                                    write!(stream, "{}", response);
                                }
                                Err(e) => println!("Failed to parse a request: {}", e),
                            }
                        }
                        Err(e) => println!("Failed to read from connection: {e:?}"),
                    }
                }
                Err(e) => println!("Couldn't get client: {e:?}"),
            }
        }
    }
}
