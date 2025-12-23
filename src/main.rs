use std::time::Duration;

use functions::generic::generic;
use functions::grep_lite::grep_lite;

fn main() {
    let a: f32 = 12.032;
    let b: f32 = 58.184;
    let c = generic::add(a, b);
    println!("The sum of {} and {} is {}", a, b, c);

    let floats = generic::add(1.2, 3.4);
    let ints = generic::add(10, 20);
    let durations = generic::add(Duration::new(5, 0),
        Duration::new(10, 0));
    println!("{}", floats);
    println!("{}", ints);
    println!("{:?}", durations);

    grep_lite::grep_lite();
    grep_lite::grep_lite_with_enum();

}
