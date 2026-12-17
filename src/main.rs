#![allow(unused_imports)]
use std::net::{TcpListener, TcpStream};
use std::io::{BufRead, BufReader, Read, Write};
use std::thread;


enum RespValue {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Vec<u8>),
    Array(Vec<RespValue>),
    Null,
}


fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                thread::spawn(|| {process_stream(_stream)});
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn process_stream(mut stream: TcpStream) {
    let mut buffer = Vec::<u8>::with_capacity(1024); // Set a buffer with length 1024 bytes
    unsafe {
        buffer.set_len(1024); // Needed so that we have writable buffer locations
    }
    let mut buffer_index_pointer: usize = 0; // We'll use this to track where the buffer has been filled with tcp byte data
    while true {
        let bytes_written_result = stream.read(&mut buffer[buffer_index_pointer..]);
        match bytes_written_result {
            Ok(bytes_written) => {
                // Some code if we've successfully written to parse the resp
                buffer_index_pointer += bytes_written;
                let (parsed_commands, new_starting_byte) = attempt_resp_parsing(&mut buffer, buffer_index_pointer);

                // TODO: Think about error propogation, buffer managment, and response
                // write the response bulk string and adjust the buffer for the new starting byte
            },
            Err(error) => {
                println!("Error Occurred: {error}");
            }
        }
    }
}

fn resp_parse_string(input_buffer: &mut Vec<u8>, buffer_index_pointer: usize) -> (RespValue, usize) {
    let mut last_value_rn = false;
    let mut current_index = buffer_index_pointer + 1;
    let start_index = current_index;
    while !(input_buffer[current_index] == b'\n' && last_value_rn) {
        if input_buffer[current_index] == b'\r' {
            last_value_rn = true;
        } else {
            last_value_rn = false;
        }
        current_index += 1;
    }
    let our_string = std::str::from_utf8(&input_buffer[start_index..current_index-1])?.to_string();
    return (RespValue::SimpleString(our_string), current_index+1);
}

fn resp_parse_error(input_buffer: &mut Vec<u8>, buffer_index_pointer: usize) -> (RespValue, usize) {
    let mut last_value_rn = false;
    let mut current_index = buffer_index_pointer + 1;
    let start_index = current_index;
    while !(input_buffer[current_index] == b'\n' && last_value_rn) {
        if input_buffer[current_index] == b'\r' {
            last_value_rn = true;
        } else {
            last_value_rn = false;
        }
        current_index += 1;
    }
    let our_string = std::str::from_utf8(&input_buffer[start_index..current_index-1])?.to_string();
    return (RespValue::Error(our_string), current_index + 1);
}

fn resp_parse_integer(input_buffer: &mut Vec<u8>, buffer_index_pointer: usize) -> (RespValue, usize) {
    let mut last_value_rn = false;
    let mut current_index = buffer_index_pointer + 1;
    let start_index = current_index;
    while !(input_buffer[current_index] == b'\n' && last_value_rn) {
        if input_buffer[current_index] == b'\r' {
            last_value_rn = true;
        } else {
            last_value_rn = false;
        }
        current_index += 1;
    }
    let value: i64 = std::str::from_utf8(&input_buffer[start_index..current_index-1])?.parse::<i64>()?;
    (RespValue::Integer(value), current_index + 1)
}

fn resp_parse_bulk_string(input_buffer: &mut Vec<u8>, buffer_index_pointer: usize) -> (RespValue, usize) {
    let mut last_value_rn = false;
    let mut current_index = buffer_index_pointer + 1;
    let start_index = current_index;
    while !(input_buffer[current_index] == b'\n' && last_value_rn) {
        if input_buffer[current_index] == b'\r' {
            last_value_rn = true;
        } else {
            last_value_rn = false;
        }
        current_index += 1;
    }
    let value: i64 = std::str::from_utf8(&input_buffer[start_index..current_index-1])?.parse::<i64>()?;
    if value == -1 {
        // null bulk string
        return (RespValue::Null, current_index + 1); // This is to point at the next index we're supposed to be at. Null only needs an extra increment
    } else if value == 0 {
        return (RespValue::BulkString(Vec::<u8>::new()), current_index + 3); // This is to point at the next index component, otherwise only adding one would have us pointing at \r in the next \r\n.
    }
    current_index += 1;
    let ret_value = RespValue::BulkString(input_buffer[current_index..current_index+(value as usize)].to_vec());
    current_index += (value as usize) + 3; // Same as the 0 value case above
    (ret_value, current_index)
}

fn resp_parse_array(input_buffer: &mut Vec<u8>, buffer_index_pointer: usize) -> (RespValue, usize) {
    // This is going to involve calling the above functions (and this one!) in a recursive fashion

    // First get the number of elements in the array - assumes we're currently pointing at "*" byte
    let mut prev_array_was_slash_r = false;
    let mut current_byte = buffer_index_pointer;
    while !(input_buffer[current_byte] == b'\n' && prev_array_was_slash_r) {
        if input_buffer[current_byte] == b'\r' {
            prev_array_was_slash_r = true;
        } else {
            prev_array_was_slash_r = false;
        }
        current_byte += 1;
    }
    // current_byte points to '\n' now. Now we obtain the number of elements in the array
    let array_elems = std::str::from_utf8(&input_buffer[buffer_index_pointer+1..current_byte-1])?.parse::<usize>()?;
    // Now we need to create a RespValue vector and return it with it's components filled
    let mut ret_value = Vec::<RespValue>::new();

    current_byte += 1;
    while ret_value.len() < array_elems {
        // iterate through the different condiditions to perform parsing and fill our ret_value array
        let mut parse_result_resp = RespValue::Null;
        if input_buffer[current_byte] == b'*' { // array
            (parse_result_resp, current_byte) = resp_parse_array(input_buffer, current_byte);
        } else if input_buffer[current_byte] == b'+' { // Simple String
            (parse_result_resp, current_byte) = resp_parse_string(input_buffer, current_byte)
        } else if input_buffer[current_byte] == b'-' { // Error
            (parse_result_resp, current_byte) = resp_parse_error(input_buffer, current_byte)
        } else if input_buffer[current_byte] == b':' { // Integer
            (parse_result_resp, current_byte) = resp_parse_integer(input_buffer, current_byte)
        } else if input_buffer[current_byte] == b'$' { // Bulk String
            (parse_result_resp, current_byte) = resp_parse_bulk_string(input_buffer, current_byte)
        }
        ret_value.push(parse_result_resp);
    }
    return (RespValue::Array(ret_value), current_byte)
}

fn attempt_resp_parsing(input_buffer: &mut Vec<u8>, buffer_index_pointer: usize) -> (Vec<RespValue>, usize) {
    let mut current_buffer_index = 0; // we're going to use this as a counter as we try to figure out the boudaries of the string

    let mut ret_vec = Vec::<RespValue>::new();
    // iterate through the bytes we have to see if we can find a full command (or multiple commands) and return the command vectors separately
    while current_buffer_index <= buffer_index_pointer {
        // find a command and it's contents through parsing.
        let mut parse_result_resp = RespValue::Null;
        if input_buffer[current_buffer_index] == b'*' { // array
            (parse_result_resp, current_buffer_index) = resp_parse_array(input_buffer, current_buffer_index);
        } else if input_buffer[current_buffer_index] == b'+' { // Simple String
            (parse_result_resp, current_buffer_index) = resp_parse_string(input_buffer, current_buffer_index);
        } else if input_buffer[current_buffer_index] == b'-' { // Error
            (parse_result_resp, current_buffer_index) = resp_parse_error(input_buffer, current_buffer_index);
        } else if input_buffer[current_buffer_index] == b':' { // Integer
            (parse_result_resp, current_buffer_index) = resp_parse_integer(input_buffer, current_buffer_index);
        } else if input_buffer[current_buffer_index] == b'$' { // Bulk String
            (parse_result_resp, current_buffer_index) = resp_parse_bulk_string(input_buffer, current_buffer_index);
        }
        ret_vec.push(parse_result_resp);
    }

    return (ret_vec, current_buffer_index);
}
