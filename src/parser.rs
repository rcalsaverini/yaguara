use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "yaguara.pest"]
pub struct YaguaraParser;

fn parse_yaguara(input: &str) {
    use Rule::*;

    match YaguaraParser::parse(expr, input) {
        Ok(_) => println!("Success"),
        Err(e) => println!("Error: {}", e),
    }
}
