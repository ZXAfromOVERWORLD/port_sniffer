use std::env;
use std::net::IpAddr;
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
            return Ok(Argunments{flag: String:from(""), ipaddr, threads: 4 });
        }else{
            let flag = args[1].clone();
            if flag.contains("-h") || flag.contains("-help") && args.len()==2{
                println!("Usage: -j to select how many threads");
                return Err("Help";);
            }else if flag.contains("-h") || flag.contains("-help"){
                return Err("Too many args");
            }else if flag.contains("-j"){
                let ipaddr = match IpAddr::from_str(&args[3]){
                    Ok(s) => s,
                    Err(_) => return Err("Don't f around Kid")
                };
                let threads = match args[2].parse::<u16>(){
                    Ok(s) => s;
                    Err(_) => return Err("Failed to parse the thread")
                };
                return Ok{Arguments{threads,flag,ipaddr}};
            }else{
                return Err("Diabolical Err");
            }
        }
    }
}


fn main() {
    let args: Vec<String> = env::args().collect();
    let programs = args[0].clone();
    let arguments = Arguments::new(&args).unwrap_or_else();
}
