use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("ridge-28d1: nothing to do");
        return;
    }
    println!("{}", args.join(" "));
}
