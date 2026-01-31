pub fn date_match (date:String)->bool{
    let number_only = regex::Regex::new(r"^\d+").unwrap();
    let re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}").unwrap();
    let reversed = regex::Regex::new(r"^\d{2}-\d{2}-\d{4}").unwrap();

    if number_only.is_match(date.as_str()){
        println!("only numbers; matched\n we can continue:");
        if re.is_match(date.as_str()){
            println!("aaaa-jj-mm format; matched");
            return true;
        }
        else if reversed.is_match(date.as_str()) {
            println!("jj-mm-aaaa format; matched");
            return true;
        }
    }
    println!("not matched");
    println!("you shal enter a valid number");
    return false;
}