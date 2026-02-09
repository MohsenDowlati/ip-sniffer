use std::{env, net::{IpAddr, TcpStream}, str::FromStr};
use std::io::{self, Write};
use std::process;

const MAX: u16 = 65535;

struct Arguments {
    ip_address: IpAddr,
    threads: u16,
}

impl Arguments {
    fn new(args: &[String]) -> Result<Arguments, &'static str> {
        if args.len()<2 {
            return Err("Not enough arguments");
        } else if args.len()>4 {
            return Err("Too many arguments");
        } else {
            let flag = args[1].clone();
            if let Ok(ip_address)= IpAddr::from_str(&flag)  {
                return Ok(Arguments { ip_address, threads: 4});
            } else {
                let flag = args[1].clone();
                if flag.contains("-h") || flag.contains("--help") && args.len() ==2 {
                    println!("Usage: \r\n
                    -h, --help: Show this help message\r\n
                    -t, --threads: Select how many threads you want (default: 4)\r\n");
                } else if flag.contains("-h") || flag.contains("--help") && args.len() > 2 {
                    return Err("Too many arguments for help flag");
                } else if flag.contains("-t") || flag.contains("--threads") {
                    if args.len() == 4 {
                        let ipaddress = match IpAddr::from_str(&args[3]) {
                        Ok(s) => s,
                        Err(_) => return Err("Invalid IP address"),
                    };
                    let threads = match args[2].parse::<u16>() {
                        Ok(s) => s,
                        Err(_) => return Err("Invalid number of threads"),
                    };
                    return Ok(Arguments {ip_address: ipaddress, threads });
                }else {
                        return Err("Not enough arguments for threads flag");
                    }
                } else {
                    return Err("Invalid Flag");
                } 
                    return Err("Invalid arguments");    
            }
    
            
        }
    }
}

fn scan(tx: std::sync::mpsc::Sender<u16>, start_port: u16, addr: IpAddr, num_threads: u16) {
    let mut port: u16 = start_port+1; 
    loop {
        match TcpStream::connect((addr, port)) {
            Ok(_) => {
                print!(".");
                io::stdout().flush().unwrap(); 
                tx.send(port).unwrap();
            }
            Err(_) => {}
        }
        if (MAX - port) <= num_threads {
            break;
        }
        port += num_threads;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let program_name = args[0].clone();
    let arguments = Arguments::new(&args).unwrap_or_else(
        |err| {
            if err.contains("help") {
                process::exit(0);
        } else {
            eprintln!("{} Error: {}", program_name, err);
            process::exit(0);
        }
    }
    );

    let num_threads = arguments.threads;
    let addr = arguments.ip_address;
    let (tx, rx) = std::sync::mpsc::channel();
    for i in 0..num_threads {
        let tx = tx.clone();
        std::thread::spawn(move || {
            scan(tx, i, addr, num_threads);
        });
    }

    let mut out = Vec::new();
    drop(tx);
    for port in rx {
        out.push(port);
    }
    out.sort();
    for port in &out {
        println!("Port {} is open", port);
    }
}
