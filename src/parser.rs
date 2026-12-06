pub mod parser {

    use std::process::exit;

    use crate::{
        ast::ast::AST,
        lexer::lexer::{LexToken, SYMBOL},
        statement_parser::{ifelse_parser::if_else_parser, let_parser, print_parser},
        utils::format_err,
    };
    #[derive(Debug)]

    pub struct Parser {
        tokens: Vec<LexToken>,
        pos: usize,
    }

    pub fn expect(token: &LexToken, expected_symbol: SYMBOL) -> bool {
        token.symbol == expected_symbol
    }

    impl Parser {
        pub fn new(tokens: Vec<LexToken>) -> Self {
            Parser { tokens, pos: 0 }
        }
        pub fn parse(&mut self) -> Vec<AST> {
            let mut ast_tokens: Vec<AST> = Vec::new();
            loop {
                let token = self.seek();
                if token.symbol == SYMBOL::A_EOF {
                    break;
                }
                match token.symbol {
                    SYMBOL::A_LET => {
                        // consume the let token
                        self.seek_and_consume();
                        match let_parser::let_parser::parse_let(self) {
                            Ok(token) => ast_tokens.push(token),
                            Err(e) => {
                                println!("{}", e);
                                exit(0)
                            }
                        }
                    }
                    SYMBOL::A_PRINT_FN => {
                        // consume the prt token
                        self.seek_and_consume();
                        match print_parser::print_parser::parse_print(self) {
                            Ok(token) => ast_tokens.push(token),
                            Err(e) => {
                                println!("{}", e);
                                exit(0)
                            }
                        }
                    }
                    SYMBOL::A_IF => {
                        // consume the if token
                        self.seek_and_consume();
                        match if_else_parser::parse_if_else(self) {
                            Ok(token) => {
                                ast_tokens.push(token);
                            }
                            Err(e) => {
                                println!("{}", e);
                                exit(0)
                            }
                        }
                    }
                    // if curl close if found that means a function/statement has ended
                    SYMBOL::A_CURL_CLOSE => {
                        break;
                    }
                    _ => {
                        println!("Parser: Unexpected token found: {}", token.val);
                        exit(0)
                    }
                }
            }
            ast_tokens
        }

        pub fn seek(&mut self) -> &LexToken {
            let token = if let Some(tok) = self.tokens.get(self.pos) {
                tok
            } else {
                panic!(
                    "Something went wrong while getting the token at index: {}",
                    self.pos
                );
            };
            token
        }
        pub fn seek_and_consume(&mut self) -> &LexToken {
            let token = if let Some(tok) = self.tokens.get(self.pos) {
                self.pos += 1;
                tok
            } else {
                panic!(
                    "Something went wrong while getting the token at index: {}",
                    self.pos
                );
            };
            token
        }
        pub fn parse_block(&mut self) -> Result<Vec<AST>, String> {
            if !expect(self.seek(), SYMBOL::A_CURL_OPEN) {
                return Err(format_err("{", &self.seek().val));
            }

            self.seek_and_consume(); // consume {

            let body = self.parse();

            if !expect(self.seek(), SYMBOL::A_CURL_CLOSE) {
                return Err("Expected '}'".to_string());
            }

            self.seek_and_consume(); // consume }

            Ok(body)
        }
    }
}
