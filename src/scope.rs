use std::collections::HashMap;

use crate::ast::ast::Types;

pub struct Scope {
    scopes: Vec<HashMap<String, Types>>,
}

impl Scope {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    pub fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn exit_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    pub fn declare(&mut self, name: String, v_type: Types) -> Result<(), String> {
        let current = self.scopes.last_mut().unwrap();

        if current.contains_key(&name) {
            return Err(format!("Variable '{}' already declared", name));
        }

        current.insert(name, v_type);

        Ok(())
    }

    pub fn lookup(&self, name: &str) -> Option<&Types> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }
}
