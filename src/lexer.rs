pub mod lexer {
    use phf::phf_map;
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum SYMBOL {
        A_LET,
        A_IDEN,
        A_TYP,
        A_EQ,
        A_STR,
        A_NUM,
        A_OPEN_PARAN,
        A_CLOSE_PARAN,
        A_PRINT_FN,
        A_EOF,
        A_SEMI_COLON,
        A_IF,
        A_ELSE,
        A_CURL_OPEN,
        A_CURL_CLOSE,
        A_LESS,
        A_GREATER,
        A_NOT,
    }
    #[derive(Clone, Debug)]
    pub struct LexToken {
        pub symbol: SYMBOL,
        pub val: String,
    }

    static SYMBOL_MAP: phf::Map<&str, SYMBOL> = phf_map! {
    "let" => SYMBOL::A_LET,
    "int" => SYMBOL::A_TYP,
    "=" => SYMBOL::A_EQ,
    "(" => SYMBOL::A_OPEN_PARAN,
    ")" => SYMBOL::A_CLOSE_PARAN,
    "prt" => SYMBOL::A_PRINT_FN,
    "str" => SYMBOL::A_TYP,
    ";" => SYMBOL::A_SEMI_COLON,
    "if" => SYMBOL::A_IF,
    "esle" => SYMBOL::A_ELSE
    };

    pub struct Lexer {
        input: String,
        pos: usize,
    }

    pub fn is_letter(char: &str) -> bool {
        ((char >= "a" && char <= "z") || (char >= "A" && char <= "Z") || (char == "_"))
            && char != ")"
            && char != "("
    }
    fn is_digit(char: &str) -> bool {
        char >= "0" && char <= "9"
    }

    impl Lexer {
        pub fn new(input: String) -> Self {
            Lexer { input, pos: 0 }
        }

        pub fn create_tokens(&mut self) -> Vec<LexToken> {
            let mut token: Vec<LexToken> = Vec::new();
            loop {
                let curr_char = self.seek();
                // println!("CURRENT: {}", curr_char);
                if curr_char == " " {
                    self.seek_and_consume();
                    continue;
                };
                if curr_char == ";" {
                    token.push(LexToken {
                        symbol: SYMBOL::A_SEMI_COLON,
                        val: curr_char,
                    });
                    return token;
                }
                match curr_char.as_str() {
                    "=" => {
                        token.push(LexToken {
                            symbol: SYMBOL::A_EQ,
                            val: curr_char,
                        });
                        self.seek_and_consume();
                    }
                    "(" => {
                        token.push(LexToken {
                            symbol: SYMBOL::A_OPEN_PARAN,
                            val: curr_char,
                        });
                        self.seek_and_consume();
                    }
                    ")" => {
                        token.push(LexToken {
                            symbol: SYMBOL::A_CLOSE_PARAN,
                            val: curr_char,
                        });
                        self.seek_and_consume();
                    }
                    "{" => {
                        token.push(LexToken {
                            symbol: SYMBOL::A_CURL_OPEN,
                            val: curr_char,
                        });
                        self.seek_and_consume();
                    }
                    "}" => {
                        token.push(LexToken {
                            symbol: SYMBOL::A_CURL_CLOSE,
                            val: curr_char,
                        });
                        self.seek_and_consume();
                    }
                    "!" => {
                        token.push(LexToken {
                            symbol: SYMBOL::A_NOT,
                            val: curr_char,
                        });
                        self.seek_and_consume();
                    }
                    ">" => {
                        token.push(LexToken {
                            symbol: SYMBOL::A_GREATER,
                            val: curr_char,
                        });
                        self.seek_and_consume();
                    }
                    "<" => {
                        token.push(LexToken {
                            symbol: SYMBOL::A_LESS,
                            val: curr_char,
                        });
                        self.seek_and_consume();
                    }
                    "\"" => {
                        token.push(self.read_str());
                    }
                    s if is_letter(s) => {
                        token.push(self.read_idn());
                    }
                    s if is_digit(s) => {
                        token.push(self.read_num());
                    }
                    _ => {
                        // even if the token is unkown read it, throwing an error fot this is the part of the parser
                        token.push(self.read_idn());
                    }
                }
            }
        }

        fn read_idn(&mut self) -> LexToken {
            let mut idn = String::new();
            while self.seek() != " " {
                if !is_digit(&self.seek()) && !is_letter(&self.seek()) {
                    break;
                }
                let curr_char = self.seek_and_consume();
                if curr_char == ";" {
                    break;
                }
                idn.push_str(&curr_char);
            }
            let symbol = SYMBOL_MAP.get(&idn).cloned();
            if let Some(sym) = symbol {
                return {
                    LexToken {
                        symbol: sym,
                        val: idn,
                    }
                };
            } else {
                return LexToken {
                    symbol: SYMBOL::A_IDEN,
                    val: idn,
                };
            };
        }
        fn read_num(&mut self) -> LexToken {
            let mut val = String::new();
            while is_digit(&self.seek()) {
                if self.seek() == ";" {
                    break;
                }
                let curr_char = self.seek_and_consume();
                val.push_str(&curr_char);
            }
            self.seek_and_consume();
            return LexToken {
                symbol: SYMBOL::A_NUM,
                val,
            };
        }

        fn read_str(&mut self) -> LexToken {
            let mut string = String::new();
            // push the starting quote into the string as consume it so the loop below can run without failing
            self.seek_and_consume();
            while self.seek() != "\"" {
                if self.seek() == ";" {
                    break;
                }
                string.push_str(&self.seek_and_consume());
            }
            // consume the ending quote
            self.seek_and_consume();
            LexToken {
                symbol: SYMBOL::A_STR,
                val: string,
            }
        }

        pub fn seek_and_consume(&mut self) -> String {
            if self.pos >= self.input.len() {
                return ";".to_string();
            };
            let char = &self.input[self.pos..self.pos + 1];
            self.pos += char.len();
            String::from(char)
        }
        pub fn seek(&mut self) -> String {
            if self.pos >= self.input.len() {
                return ";".to_string();
            };
            let char = &self.input[self.pos..self.pos + 1];
            String::from(char)
        }
    }
}
