pub mod pcx;

use pcx::Pcx;

fn main() {
    println!("Hello, world!");

    let cmap : Pcx = Pcx::new("cmap.pcx");
    let emap : Pcx = Pcx::new("emap.pcx");
    println!("{:?}", cmap.get_header());
    println!("{:?}", emap.get_header());
}