pub mod if_else_parser {
    use std::process::exit;

    use crate::{
        ast::ast::{AST, ComparisonOperator, Condition, IfStatement, get_expression_type},
        lexer::lexer::{LexToken, SYMBOL},
        parser::parser::{Parser, expect},
        utils::{check_if_condition_all_possible_value, format_err},
    };

    fn compare_next_comparison_operator(
        first_val: &LexToken,
        should_be_this_symbol: SYMBOL,
        parser: &mut Parser,
        output_operator: ComparisonOperator,
    ) -> Result<Condition, String> {
        let next_operator = &parser.seek_and_consume().clone();
        let value = parser.seek_and_consume();
        if expect(next_operator, should_be_this_symbol) {
            return match check_if_condition_all_possible_value(value) {
                Ok(_) => Ok(Condition {
                    value1: get_expression_type(&first_val.symbol, String::from(&first_val.val)),
                    operator: output_operator,
                    value2: get_expression_type(&value.symbol, String::from(&value.val)),
                }),
                Err(e) => Err(e),
            };
        } else {
            if next_operator.symbol == SYMBOL::A_GREATER {
                return Ok(Condition {
                    value1: get_expression_type(&first_val.symbol, String::from(&first_val.val)),
                    operator: ComparisonOperator::GT,
                    value2: get_expression_type(&value.symbol, String::from(&value.val)),
                });
            } else if next_operator.symbol == SYMBOL::A_LESS {
                return Ok(Condition {
                    value1: get_expression_type(&first_val.symbol, String::from(&first_val.val)),
                    operator: ComparisonOperator::LT,
                    value2: get_expression_type(&value.symbol, String::from(&value.val)),
                });
            } else {
                return Err("Invalid comparison operator sequence".to_string());
            }
        };
    }

    fn all_possible_comparison_operator(
        parser: &mut Parser,
        first_value: &LexToken,
    ) -> Result<Vec<Condition>, String> {
        let mut conditions: Vec<Condition> = Vec::new();
        let starting_comparison_operator = parser.seek_and_consume().clone();
        match starting_comparison_operator.symbol {
            SYMBOL::A_EQ => {
                match compare_next_comparison_operator(
                    first_value,
                    SYMBOL::A_EQ,
                    parser,
                    ComparisonOperator::EQ,
                ) {
                    Ok(condition) => conditions.push(condition),
                    Err(e) => return Err(e),
                };
            }
            SYMBOL::A_NOT => {
                match compare_next_comparison_operator(
                    first_value,
                    SYMBOL::A_EQ,
                    parser,
                    ComparisonOperator::NEQ,
                ) {
                    Ok(condition) => conditions.push(condition),
                    Err(e) => return Err(e),
                };
            }
            SYMBOL::A_GREATER => {
                // this will return both >= or >
                match compare_next_comparison_operator(
                    first_value,
                    SYMBOL::A_EQ,
                    parser,
                    ComparisonOperator::GTE,
                ) {
                    Ok(condition) => conditions.push(condition),
                    Err(e) => return Err(e),
                };
            }
            SYMBOL::A_LESS => {
                // this will return both >= or >
                match compare_next_comparison_operator(
                    first_value,
                    SYMBOL::A_EQ,
                    parser,
                    ComparisonOperator::LTE,
                ) {
                    Ok(condition) => conditions.push(condition),
                    Err(e) => return Err(e),
                }
            }
            _ => {
                return Err(format!(
                    "Unkown comparison operator: {}",
                    starting_comparison_operator.val
                ));
            }
        };
        return Ok(conditions);
    }

    fn else_parser(parser: &mut Parser) -> Result<Vec<AST>, String> {
        let curl_open = parser.seek_and_consume();
        if !expect(curl_open, SYMBOL::A_CURL_OPEN) {
            return Err(format_err("{", &curl_open.val));
        }
        let body = parser.parse();
        println!("{:?}", body);
        Ok(body)
    }

    pub fn parse_if_else(parser: &mut Parser) -> Result<AST, String> {
        let first_parameter = parser.seek_and_consume();
        match check_if_condition_all_possible_value(&first_parameter) {
            Ok(_) => {}
            Err(e) => {
                println!("First Parameter Check:{}", e);
                return Err(e);
            }
        }
        let first_parameter = &first_parameter.clone();
        // use use seek because seek_and_consume has updated the idx to the next value, so we do seek to only get the value and if's curly open then the if condition only has one value like if (true) {do do something}
        // seek is also necessary because in all_possible_comparison_operator we do seek and consume to get the starting comparison operator, if we were to do seek_and_consume then the all_possible_comparison_operator will
        // get the second comparison operator as the first operator which is not what we want
        let is_curly_start = parser.seek();
        // if this is false, then that means that there are multiple values to compare
        if is_curly_start.symbol == SYMBOL::A_CURL_OPEN {
            parser.seek_and_consume();
            let condition_body = parser.parse();

            let is_else = &parser.seek().clone();
            let mut else_body: Vec<AST> = Vec::new();
            if is_else.symbol == SYMBOL::A_ELSE {
                // consume the else block only if exists
                parser.seek_and_consume();
                else_body = match else_parser(parser) {
                    Ok(body) => body,
                    Err(e) => {
                        return Err(e);
                    }
                };
            }
            let ast = AST::IfStatement(IfStatement {
                condition: Vec::from([Condition {
                    value1: get_expression_type(
                        &first_parameter.symbol,
                        String::from(&first_parameter.val),
                    ),
                    operator: ComparisonOperator::SELF,
                    value2: get_expression_type(
                        &first_parameter.symbol,
                        String::from(&first_parameter.val),
                    ),
                }]),
                body: condition_body,
                else_body,
            });
            let end = parser.seek_and_consume();
            if !expect(end, SYMBOL::A_SEMI_COLON) {
                println!("{:?}", end.symbol);
                return Err("Missing semi colon at the end of if block".to_string());
            }
            return Ok(ast);
        };
        let conditions: Vec<Condition>;
        // check all the possible combinations of comparison operator
        match all_possible_comparison_operator(parser, first_parameter) {
            Ok(conditon) => {
                conditions = conditon;
            }
            Err(e) => {
                return Err(e);
            }
        };
        let curl_open = parser.seek_and_consume();
        if !expect(curl_open, SYMBOL::A_CURL_OPEN) {
            return Err(format_err("{", &curl_open.val));
        }
        let condition_body = parser.parse();
        let is_else = &parser.seek().clone();
        println!("Is Else Value {}, symbol {:?}", is_else.val, is_else.symbol);
        let mut else_body: Vec<AST> = Vec::new();
        if is_else.symbol == SYMBOL::A_ELSE {
            // consume the else block only if exists
            parser.seek_and_consume();
            match else_parser(parser) {
                Ok(body) => {
                    println!("Body: {:?}", body);
                    else_body = body;
                }
                Err(e) => {
                    return Err(e);
                }
            };
        }
        let end = parser.seek_and_consume();
        if !expect(end, SYMBOL::A_SEMI_COLON) {
            println!("Full: {:?}", end.symbol);
            return Err("Missing semi colon at the end of if block".to_string());
        }
        let ast = AST::IfStatement(IfStatement {
            condition: conditions,
            body: condition_body,
            else_body,
        });
        println!("{:?}", ast);
        Ok(ast)
    }
}
