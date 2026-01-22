/**
 * Chat Server Example
 * 
 * Simple broadcast single-line text-only chat server. 
 * 
 * Author: Tensor-Programming, Viola Söderlund <violaso@kth.se>
 * Last updated: 2021-01-21
 * 
 * See: https://github.com/tensor-programming/Rust_client-server_chat
 */

use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::sync::{Mutex, mpsc, Arc};
use std::thread;

/* Address to server. */
const SERVER_ADDR: &str = "127.0.0.1:6000";

/**
 * Sleep (current thread) for 100 milliseconds.
 */
fn sleep() {
    thread::sleep(::std::time::Duration::from_millis(100));
}

fn main() {
    // connect to server
    let server = match TcpListener::bind(SERVER_ADDR) {
        Ok(_client) => {
            println!("Opened server at: {}", SERVER_ADDR);
            _client
        },
        Err(_) => {
            println!("Failed to connect to socket at: {}", SERVER_ADDR);
            std::process::exit(1)
        }
    };
    
    // prevent io stream operation from blocking sockets in case of slow communication
    server.set_nonblocking(true).expect("Failed to stop non-blocking!");

    let mut clients = vec![];

    // create channel for communication between threads
    let (sender, receiver) = mpsc::channel::<String>();
    // create the shared poke counter that is protected by being hidden inside an Mutex and Arc
    let poke_counter = Arc::new(Mutex::new(0));

    loop {
        /* Start listening thread on new connecting client. */
        if let Ok((mut socket, addr)) = server.accept() {

            println!("Client {} connected.", addr);

            let _sender = sender.clone();
            // create a copy of the poke counter for each client
            let local_poke = poke_counter.clone();

            clients.push(
                socket.try_clone().expect("Failed to clone client! Client wont receive messages!"));

            thread::spawn(move || loop {

                /*here the message length is read from the stream
                which is used to tell how much to read from the stream next*/
                let mut buff_length = [0u8; 1];
                let mut buff_length2 = 0;

                match socket.read_exact(&mut buff_length) {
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
                
                let mut msg_buff = vec![0; buff_length2];

                /* Read and relay message from client. */
                match socket.read_exact(&mut msg_buff) {
                    // received message
                    Ok(_) => {
                        let _msg = msg_buff
                            .into_iter()
                            .collect::<Vec<_>>();
                        let mut msg = String::from_utf8(_msg).expect("Invalid UTF-8 message!");

                        // lock the poke counter so that no one else can access it at the same time and initiate a data race
                        // It works because of mutex, standing for mutual exclusion
                        let mut counter = local_poke.lock().unwrap();

                        // Check if the message is any keyword and execute correct command if so
                        match msg.to_lowercase().as_str() {
                            "poke" => {                                
                                msg +=  "\nThe network has been poked!";
                                *counter+=1;},
                            "unpoke" => {
                                if *counter > 0 {                                    
                                    msg +=  "\nThe network has been unpoked!";
                                    *counter-=1;
                                } else {
                                    msg +=  "\nThe network doesn't have any pokes!";               
                                }
                                },
                            "poked" => msg = format!("{}\nNumber of pokes: {}", msg, *counter),
                            _ => {}
                        }

                        println!("{}: {:?}", addr, msg);

                        _sender.send(msg).expect("Failed to relay message!");
                    }, 
                    // no message in stream
                    Err(ref err) if err.kind() == ErrorKind::WouldBlock => (),
                    // connection error
                    Err(_) => {
                        println!("Closing connection with: {}", addr);
                        break;
                    }
                }

                sleep();
            });
        }

        /* Broadcast incoming messages. */
        if let Ok(msg) = receiver.try_recv() {

            // send message to all clients
            clients = clients.into_iter().filter_map(|mut client| {
                // Increased the maximum character limit to 255, dynamically adapts based on size
                let length: u8 = if msg.len() > 255 {255 as u8} else {msg.len() as u8};
                let mut msg_buff = Vec::with_capacity(1 + msg.len());
                
                // Sends a byte representing character length first, tells the reciever how long the message is
                msg_buff.push(length);
                msg_buff.extend_from_slice(&msg.clone().into_bytes());

                client.write_all(&msg_buff).map(|_| client).ok()
            }).collect::<Vec<_>>();
        }

        sleep();
    }
}