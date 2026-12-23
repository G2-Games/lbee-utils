use std::{env::args, fs::File};

use luca_pak::{Pak, PakLimits};

fn main() {
    env_logger::init();

    let filename = args().skip(1).next().unwrap();

    let mut pak_file = File::open(&filename).unwrap();
    let pak = Pak::decode(&mut pak_file, filename.into(), PakLimits::default()).unwrap();

    println!("{:#?}", pak.header());

    // for c in pak.entries() {
    //     println!("{} & {}", c.underlay().unwrap().0, c.underlay().unwrap().1);
    //     // println!("{:02X?}", c.unknown1.unwrap());
    //     // print!("?: {}", u16::from_le_bytes(c.unknown1.unwrap()[0..2].try_into().unwrap()));
    //     // print!(" ?: {}", u16::from_le_bytes(c.unknown1.unwrap()[2..4].try_into().unwrap()));
    //     // print!(" ?: {}", u16::from_le_bytes(c.unknown1.unwrap()[4..6].try_into().unwrap()));
    //     // println!(" ?: {}", u16::from_le_bytes(c.unknown1.unwrap()[6..8].try_into().unwrap()));
    // }
}
