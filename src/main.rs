use crossterm::{event::{ poll, read}, terminal::{disable_raw_mode, enable_raw_mode}};
use std::{ thread::sleep, time::{Duration, SystemTime}};
use std::io::{self};
const COUAT_SIZE: usize = 32;
const MAX_SECND:f64 =10.0;
const DUR:f64 = 0.8; 
struct Court {
    _width: u32,
    block:Vec<char>,
}

fn draw(corte:&Court) {
    let buf:String = corte.block.iter().collect();
    println!("\x1b[1;1H{}",buf);
}

fn update_count(elapsed:&f64 ,court:&mut Court){
    let gauge_size =COUAT_SIZE-2;
    let amari:usize = ((MAX_SECND-*elapsed)/MAX_SECND*gauge_size as f64) as usize;
    court.block[0] = '|';
    for i in 0..gauge_size {
        if i<amari{
            court.block[i+1] = '*';
        }else{
            court.block[i+1] = ' ';
        }
    }
    court.block[ COUAT_SIZE-1 ]= '|';
}

fn game_loop(elapsed:&mut f64) {
    let mut time = SystemTime::now();
    let mut court =Court{
        _width:(COUAT_SIZE) as u32,
        block:vec![' '; COUAT_SIZE],
    };

    loop {
        time += Duration::from_nanos(16_666_667);
        if let Ok(dur)=time.duration_since(SystemTime::now()){
            sleep(dur);
            *elapsed += 1.0/60.0;
            update_count(&elapsed ,&mut court);
            draw(&mut court);
            println!("\x1b[2;1H{:.1}sec", elapsed);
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

    // Result判定
    if MAX_SECND-DUR < elapsed && elapsed <= MAX_SECND+DUR {
        println!("\nGame End");
        println!("\nClear!!");
    }else{
        println!("\nGame Over");
    }
}
