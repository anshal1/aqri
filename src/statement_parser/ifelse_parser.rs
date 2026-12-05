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

    fn is_using_mulitple_comparison_operator(next_operator: &SYMBOL) -> bool {
        match next_operator {
            SYMBOL::A_GREATER => true,
            SYMBOL::A_LESS => true,
            SYMBOL::A_EQ => true,
            SYMBOL::A_NOT => true,

            _ => false,
        }
    }

    fn get_comparision_operator_from_symbol(symbol: &SYMBOL) -> Result<ComparisonOperator, String> {
        match symbol {
            // only these two can be used alone (for now)
            SYMBOL::A_GREATER => Ok(ComparisonOperator::GT),
            SYMBOL::A_LESS => Ok(ComparisonOperator::LT),
            _ => Err("Unknown comparison operator".to_string()),
        }
    }

    fn all_possible_comparison_operator(
        parser: &mut Parser,
        first_value: &LexToken,
    ) -> Result<Vec<Condition>, String> {
        let mut conditions: Vec<Condition> = Vec::new();
        let starting_comparison_operator = parser.seek_and_consume().clone();
        let next_operator = &parser.seek().clone();
        if !is_using_mulitple_comparison_operator(&next_operator.symbol) {
            let operator =
                match get_comparision_operator_from_symbol(&starting_comparison_operator.symbol) {
                    Ok(ope) => ope,
                    Err(e) => {
                        return Err(e);
                    }
                };
            // if is_using_mulitple_comparison_operator then next_operator will the second value
            parser.seek_and_consume();
            return Ok(Vec::from([Condition {
                value1: get_expression_type(&first_value.symbol, String::from(&first_value.val)),
                operator: operator,
                value2: get_expression_type(
                    &next_operator.symbol,
                    String::from(&next_operator.val),
                ),
            }]));
        }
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
        let mut else_body: Vec<AST> = Vec::new();
        if is_else.symbol == SYMBOL::A_ELSE {
            // consume the else block only if exists
            parser.seek_and_consume();
            match else_parser(parser) {
                Ok(body) => {
                    else_body = body;
                }
                Err(e) => {
                    return Err(e);
                }
            };
        }
        let end = parser.seek_and_consume();
        if !expect(end, SYMBOL::A_SEMI_COLON) {
            return Err("Missing semi colon at the end of if block".to_string());
        }
        let ast = AST::IfStatement(IfStatement {
            condition: conditions,
            body: condition_body,
            else_body,
        });
        Ok(ast)
    }
}
