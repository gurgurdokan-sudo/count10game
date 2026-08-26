use crossterm::{event::{ poll, read}, terminal::{disable_raw_mode, enable_raw_mode}};
use std::{ thread::sleep, time::{Duration, SystemTime}};
use std::io::{self};
const COAT_SIZE: i32 = 64;
fn draw() {
    let mut buf = String::from("");
    buf += "|";
    for _ in 0..COAT_SIZE {
        buf += " ";
    }
    buf += "|";
    println!("\x1b[1;1H{}", buf)
}

fn game_loop(elapsed:&mut f64) {
    let mut time = SystemTime::now();
    loop {
        time += Duration::from_nanos(16_666_667);
        if let Ok(dur)=time.duration_since(SystemTime::now()){
            sleep(dur);
            *elapsed += 1.0/60.0;
            draw();
            println!("\x1b[2;1H{}", &elapsed);

            if poll(Duration::from_millis(0)).unwrap(){
                let _ =read().unwrap();
                break;
            }
        }
    }
}
fn main() {
    println!("\x1b[2J{}","Enterでゲーム開始");
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    while poll(Duration::from_millis(0)).unwrap() {
        let _ =read(); //バッファの中の文字を削除
    }
    println!("\x1b[2J");
    let mut elapsed:f64 = 0.0;
    enable_raw_mode().unwrap();
    game_loop(&mut elapsed);
    disable_raw_mode().unwrap();
    if elapsed < 9.0{
        println!("\nGame Over");
    }else if elapsed<=10.9{
        println!("\nGame End");
        println!("\nCrear!!");
    }else{
        println!("\nGame Over");
    }
}
