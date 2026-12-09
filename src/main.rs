mod ast;
mod codegen;
mod lexer;
mod parser;
mod scope;
mod statement_parser;
mod type_checker;
mod utils;

use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    process::exit,
};

use crate::lexer::lexer::LexToken;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        println!("Input file not provided");
        exit(0);
    }
    if !&args[1].ends_with(".aqri") {
        println!("Invalid file type");
        exit(0);
    }
    let file = File::open(&args[1]).unwrap();
    let buf = BufReader::new(file);
    let mut lex_tokens: Vec<LexToken> = Vec::new();
    let mut buffer = String::new();
    for line in buf.lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => panic!("{}", e),
        };
        for ch in line.chars() {
            if ch == ';' {
                buffer.push(ch);
                let mut lex = lexer::lexer::Lexer::new(String::from(&buffer));
                lex_tokens.append(&mut lex.create_tokens());
                buffer.clear();
            } else {
                buffer.push(ch);
            }
        }
    }
    if !buffer.is_empty() {
        let mut lex = lexer::lexer::Lexer::new(String::from(&buffer));
        lex_tokens.append(&mut lex.create_tokens());
        buffer.clear();
    }
    lex_tokens.push(LexToken {
        symbol: lexer::lexer::SYMBOL::A_EOF,
        val: "EOF".to_string(),
    });
    println!("Lexer Completed");
    // println!("{:?}", lex_tokens);
    let mut parser = parser::parser::Parser::new(lex_tokens);
    let ast = parser.parse();
    println!("Parser completed");
    println!("{:?}", ast);
    let mut a_type_checker = type_checker::checker::type_checker::TypeChecker::new();
    a_type_checker.checker(&ast);
    println!("Typechecker completed");

    let mut translater = codegen::generate_asm::generate_asm::Codegen::new(&ast);
    translater.generate();
    // translater.create_asm_file();
}
