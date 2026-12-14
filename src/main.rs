#![allow(unused_imports)]
use std::net::{TcpListener, TcpStream};
use std::io::{BufRead, BufReader, Write};
use std::thread;


fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                thread::spawn(|| {process_stream(_stream)});

                // write!(_stream, "+PONG\r\n");
                // println!("PONG");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn process_stream(mut stream: TcpStream) {
    while true {
        let mut reader = BufReader::new(&stream);
        let mut our_string = String::new();
        reader.read_line(&mut our_string);
        write!(stream, "+PONG\r\n");
    }
}
