mod date_match;

fn main() {

    let args: Vec<String> = std::env::args().collect();

    if args.len() >0 {
        if args[2] == "date-match" {
            println!("date-match function called:");
            let matches: bool = date_match::date_match(args[3].as_str().to_string());
            if matches{
                println!("dates passed is  matching");
            }else{
                println!("dates dont match");
            }
        }
    }

    println!("Hello, world!");
}

