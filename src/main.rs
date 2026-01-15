use rand::prelude::*;

fn main() {
    let mut rng: ThreadRng = rand::rng();
    let mut lines: [i32; 6] = [0; 6];

    for number in 1..=6 {
        lines[number - 1] = rng.random_range(6..=9);
    }

    for number in lines.iter().rev()  {

            match number {
            6 => println!("--- X ---"),
            7 => println!("---------"),
            8 => println!("---   ---"),
            9 => println!("----X----"),
            _ => (),
        }
    }
}
