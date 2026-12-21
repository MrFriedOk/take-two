use mpd::Client;

fn main() {
    static PORT: &str = "6600";
    static IP: &str = "127.0.0.1";
    let addr: &str = &format!("{}:{}", IP, PORT);
    let mut client = Client::connect(addr).expect("client");
    println!("{:?}", client.status())
}
