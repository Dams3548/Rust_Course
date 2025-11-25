use std::net::UdpSocket;
use std::io::{self, Write};
use std::str;

fn main() {
    
    let socket = UdpSocket::bind("0.0.0.0.9005").expect("Couldn't bind to the provided address");
    socket.set_broadcast(true).expect("Unable to enable set broadcast");
    socket.connect("10.131.33.255:9050").expect("Couldn't connect to the provided address");

    println!("Welcome to the DCS Peer to Peer Chatroom!");

    loop {
        ;

        match get_user_input().as_str() {
            "1" => {

            }
            "2" => {

            }
        }
    }
}

fn get_user_input() -> String {
    println!("Enter 1 to send a message, and enter 2 to receive a message");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    return input
}

fn receive_message() -> String {
    let mut buf: [u8; 1024];
    let (number_of_bytes, src_addr) = socket.recv_from(&mut buf)
                          .expect("Didn't receive data");
    let filled_buf = &mut buf [..number_of_bytes];
    let message = str::from_utf8(&filled_buf).expect("Invalid message");
    println!("{}", message);
}

fn send_message() -> {
    input = get_user_input();
    socket.send_to(&[0; 10], "127.0.0.1:4242").expect("couldn't send data");

}