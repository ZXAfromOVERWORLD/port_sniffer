use std::env;
use std::io::{self, Write};
use std::net::{TcpStream,IpAddr, SocketAddr};
use std::str::FromStr;
use std::process;
use std::thread;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

const MAX:u16 = 65535;

struct Arguments{
    flag: String,
    ipaddr:IpAddr,
    threads: u16,
}

impl Arguments{
    fn new(args: &[String])-> Result<Arguments, &'static str>{
        if args.len() < 2{
            return Err("not enough Arguments");
        }
        else if args.len() > 4{
            return Err("Too many arguments");
        }
        let f = args[1].clone();
        if let Ok(ipaddr) = IpAddr::from_str(&f){
            return Ok(Arguments {flag: String::from(""), ipaddr, threads: 4 });
        }else{
            let flag = args[1].clone();
            if (flag.contains("-h") || flag.contains("-help")) && args.len()==2{
                println!("Usage: -j to select how many threads");
                return Err("Help");
            }else if flag.contains("-h") || flag.contains("-help"){
                return Err("Too many args");
            }else if flag.contains("-j"){
                let ipaddr = match IpAddr::from_str(&args[3]){
                    Ok(s) => s,
                    Err(_) => return Err("Don't f around Kid")
                };
                let threads = match args[2].parse::<u16>(){
                    Ok(s) => s ,
                    Err(_) => return Err("Failed to parse the thread")
                };
                return Ok(Arguments{threads,flag,ipaddr});
            }else{
                return Err("Diabolical Err");
            }
        }
    }
}

fn scan(tx: Sender<u16>, start_port: u16, addr: IpAddr, num_threads: u16) {
    let mut port = start_port;
    loop {
        if port > MAX {
            break;
        }

        if TcpStream::connect_timeout(&SocketAddr::new(addr, port), Duration::from_millis(100)).is_ok() {
            print!(".");
            io::stdout().flush().unwrap();
            tx.send(port).unwrap();
        }

        if port > MAX.saturating_sub(num_threads) {
            break;
        }
        port += num_threads;
    }
}



fn main() {
    let args: Vec<String> = env::args().collect();
    let programs = args[0].clone();
    let arguments = Arguments::new(&args).unwrap_or_else(
        |err| {
            if err.contains("help") || err.contains("Help"){
                process::exit(0);
            }else{
                eprintln!("{} problem parsing arguments {}", programs, err);
                process::exit(0);
            }
        } 
        );
    let num_threads = arguments.threads;
    let addr = arguments.ipaddr;
    let (tx, rx) = channel();
    for i in 0..num_threads{
        let tx = tx.clone();
        let addr = addr.clone();

        thread::spawn(move || {
            scan(tx , i , addr, num_threads);
        });
    }
    let mut out = vec![];
    drop(tx);
    for p in rx {
        out.push(p);
    }

    println!("");
    out.sort();
    for v in out{
        println!("{} is open", v )
    }
    
}
