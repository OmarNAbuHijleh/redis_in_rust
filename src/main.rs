#![allow(unused_imports)]
use std::net::{TcpListener, TcpStream};
use std::io::Write;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                write!(_stream, "+PONG\r\n");
                println!("PONG");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
