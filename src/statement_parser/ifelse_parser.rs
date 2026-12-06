pub mod if_else_parser {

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

    pub fn parse_if_else(parser: &mut Parser) -> Result<AST, String> {
        // Consume the first condition value
        let first_parameter = parser.seek_and_consume().clone();

        check_if_condition_all_possible_value(&first_parameter)?;

        // Determine whether this is a standalone condition or a comparison
        let conditions = if parser.seek().symbol == SYMBOL::A_CURL_OPEN {
            // Example: if true { ... }
            vec![Condition {
                value1: get_expression_type(&first_parameter.symbol, first_parameter.val.clone()),
                operator: ComparisonOperator::SELF,
                value2: get_expression_type(&first_parameter.symbol, first_parameter.val.clone()),
            }]
        } else {
            // Example: if x > 10 { ... }
            all_possible_comparison_operator(parser, &first_parameter)?
        };

        // Parse the if block
        let body = parser.parse_block()?;

        // Parse optional else block
        let else_body = if parser.seek().symbol == SYMBOL::A_ELSE {
            parser.seek_and_consume(); // consume else
            parser.parse_block()?
        } else {
            Vec::new()
        };

        let end = parser.seek_and_consume();

        if !expect(end, SYMBOL::A_SEMI_COLON) {
            return Err("Missing semicolon at the end of if block".to_string());
        }

        Ok(AST::IfStatement(IfStatement {
            condition: conditions,
            body,
            else_body,
        }))
    }
}
