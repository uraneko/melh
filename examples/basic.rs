use melh::salt;

fn main() {
    println!("{:?}", String::from_utf8_lossy(&salt()));
}
