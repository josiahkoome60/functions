/* Displays the line with a line number */
pub fn grep_lite() {
    let search_term = "picture";
    let quote = "\
Every face, every shop, bedroom window, public-house, and dark square is
a picture feverishly turned--in search of what? It is the same with books.
What do we seek through millions of pages? 
When my dear shall I see a picture of you?";
    let mut line_num: usize = 1;

    for line in quote.lines() {
        if line.contains(search_term) {
            println!("{}: {}", line_num, line);
        }
        line_num += 1;
    }
}

/* Uses the enumerate() method, alongside method chaining. 
* Enumerate returns the next number, which has been incremented by 1,
* starting from zero. 
* */
pub fn grep_lite_with_enum() {
    let search_term = "picture";
    let quote = "\
Every face, every shop, bedroom window, public-house, and dark square is
a picture feverishly turned--in search of what? It is the same with books.
What do we seek through millions of pages? 
When my dear shall I see a picture of you?";
    for (i, line) in quote.lines().enumerate() {
        if line.contains(search_term) {
            let line_num = i + 1;
            println!("{}: {}", line_num, line);
        }
    }
}
