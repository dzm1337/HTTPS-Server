use crate::http::Request;
use std::convert::TryFrom;
use std::io::Read;
use std::net::TcpListener;

pub struct Server {
    addr: String,
}

impl Server {
    pub fn new(addr: String) -> Self {
        Self { addr }
    }

    pub fn run(self) {
        println!("Listening on port: {}", &self.addr[10..]);
        let listener = TcpListener::bind(&self.addr).expect("Error: Failed to listen");
        loop {
            match listener.accept() {
                Ok((mut stream, addr)) => {
                    let mut buffer: [u8; 1024] = [0; 1024];
                    match stream.read(&mut buffer) {
                        Ok(_) => {
                            // :? means that we want to use the debugger formatter
                            println!("Received a request: {}", String::from_utf8_lossy(&buffer));
                            match Request::try_from(&buffer[..]) {
                                Ok(request) => {}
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
