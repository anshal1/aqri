pub mod print_parser {
    use crate::{
        ast::ast::{AST, FnCall, get_expression_type},
        lexer::lexer::SYMBOL,
        parser::parser::{Parser, expect},
        utils::format_err,
    };

    pub fn parse_print(parser: &mut Parser) -> Result<AST, String> {
        let open_param = parser.seek_and_consume();
        if !expect(open_param, SYMBOL::A_OPEN_PARAN) {
            return Err(format_err("open param '('", &open_param.val));
        };
        let fn_parameter = parser.seek_and_consume();
        if fn_parameter.symbol == SYMBOL::A_CLOSE_PARAN {
            let end = parser.seek_and_consume();
            if !expect(end, SYMBOL::A_STAT_END) {
                return Err(format!(
                    "Expected statement end character which is a new line character, instead got: {}",
                    end.val
                ));
            }
            return Ok(AST::FnCall(FnCall {
                name: "prt".to_string(),
                parameter: Vec::new(),
            }));
        };
        if !expect(fn_parameter, SYMBOL::A_IDEN)
            && !expect(fn_parameter, SYMBOL::A_STR)
            && !expect(fn_parameter, SYMBOL::A_NUM)
        {
            return Err(format_err("a valid value for print", &fn_parameter.val));
        };
        let value = fn_parameter.clone();
        let end_param = parser.seek_and_consume();
        if !expect(end_param, SYMBOL::A_CLOSE_PARAN) {
            return Err(format_err("open param '('", &end_param.val));
        };
        let end = parser.seek_and_consume();
        if !expect(end, SYMBOL::A_STAT_END) {
            return Err(format!(
                "Expected statement end character which is a new line character, instead got: {}",
                end.val
            ));
        }
        Ok(AST::FnCall(FnCall {
            name: "prt".to_string(),
            parameter: Vec::from([get_expression_type(&value.symbol, value.val)]),
        }))
    }
}
