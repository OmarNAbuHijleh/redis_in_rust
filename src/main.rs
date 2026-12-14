#![allow(unused_imports)]
use std::net::{TcpListener, TcpStream};
use std::io::{BufRead, BufReader, Read, Write};
use std::thread;


fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("processing stream");
                thread::spawn(|| {process_stream(_stream)});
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
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer);
        println!("About to parse");
        parse_resp(buffer);
        write!(stream, "+PONG\r\n");
    }
}

fn parse_resp(input_buffer: Vec<u8>) -> Vec<String> {
    // The second byte is going to be a value we can parse into an integer containing the number of commands we'll have in this statement
    println!("About to parse (inside function)");
    let response_vec = Vec::<String>::new();
    println!("{:?}", input_buffer);



    return response_vec;
}
