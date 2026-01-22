/**
 * Chat Client Example
 * 
 * Simple broadcast single-line text-only chat client. 
 * 
 * Author: Tensor-Programming, Viola Söderlund <violaso@kth.se>
 * Last updated: 2021-01-21
 * 
 * See: https://github.com/tensor-programming/Rust_client-server_chat
 */

use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{self, TryRecvError};
use std::thread;
use std::time::Duration;

/* Address to server. */
const SERVER_ADDR: &str = "127.0.0.1:6000";

fn main() {
    // connect to server
    let mut client = match TcpStream::connect(SERVER_ADDR) {
        Ok(_client) => {
            println!("Connected to server at: {}", SERVER_ADDR);
            _client
        },
        Err(_) => {
            println!("Failed to connect to server at: {}", SERVER_ADDR);
            std::process::exit(1)
        }
    };
    // prevent io stream operation from blocking socket in case of slow communication
    client.set_nonblocking(true).expect("Failed to initiate non-blocking!");

    // create channel for communication between threads
    let (sender, receiver) = mpsc::channel::<String>();

    /* Start thread that listens to server. */
    thread::spawn(move || loop {

         /* Send message in channel to server. */
        match receiver.try_recv() {
            // received message from channel
            Ok(msg) => {
                if msg.is_empty() {
                    continue;
                }

                // Increased the maximum character limit to 255, dynamically adapts based on size
                let length: u8 = if msg.len() > 255 {255 as u8} else {msg.len() as u8};
                let mut msg_buff = Vec::with_capacity(1 + msg.len());

                // Sends a byte representing character length first, tells the reciever how long the message is
                msg_buff.push(length);
                msg_buff.extend_from_slice(&msg.clone().into_bytes());

                if client.write_all(&msg_buff).is_err() {
                    println!("Failed to send message!")
                }
            }, 
            // no message in channel
            Err(TryRecvError::Empty) => (),
            // channel has been disconnected (main thread has terminated)
            Err(TryRecvError::Disconnected) => break
        }
        
        /*here the message length is read from the stream
        which is used to tell how much to read from the stream next*/
        let mut buff_length = [0u8; 1];
        let mut buff_length2 = 0;

        match client.read_exact(&mut buff_length) {
            // received message
            Ok(_) => {
                buff_length2 = buff_length[0] as usize;
            },
            // no message in stream
            Err(ref err) if err.kind() == ErrorKind::WouldBlock => continue,
            // connection error
            Err(_) => {
                println!("Lost connection with server!");
                break;
            }
        }
        
        let mut msg_buffer = vec![0; buff_length2];

        /* Read message from server. */
        match client.read_exact(&mut msg_buffer) {
            // received message
            Ok(_) => {
                // read until end-of-message (zero character)
                let _msg = msg_buffer
                    .into_iter()
                    .collect::<Vec<_>>();
                let msg = String::from_utf8(_msg).expect("Invalid UTF-8 message!");

                println!("Message: {}", msg);
            },
            // no message in stream
            Err(ref err) if err.kind() == ErrorKind::WouldBlock => (),
            // connection error
            Err(_) => {
                println!("Lost connection with server!");
                break;
            }
        }

        thread::sleep(Duration::from_millis(100));
    });

    /* Listen for and act on user messages. */
    println!("Chat open:");
    loop {
        let mut msg_buffer = String::new();

        // wait for user to write message
        io::stdin().read_line(&mut msg_buffer).expect("Failed to read user message!");

        let msg = msg_buffer.trim().to_string();
        if msg.is_empty() {continue;}

        // quit on message ":quit" or on connection error
        if msg == ":quit" || sender.send(msg).is_err() {break}
    }

    println!("Closing chat...");
}