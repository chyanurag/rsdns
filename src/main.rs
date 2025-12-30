use std::net::UdpSocket;
use rsdns::{Result, handle_query};

fn main() -> Result<()> {

    let socket = UdpSocket::bind(("0.0.0.0", 2053))?;

    loop {
        match handle_query(&socket) {
            Ok(_) => {},
            Err(e) => eprintln!("An error occured : {e}")
        }
    }


}
