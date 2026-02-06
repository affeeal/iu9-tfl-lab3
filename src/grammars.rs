#![allow(dead_code)]

use bnf::{Grammar, GrammarParser};

use crate::{
    automata::Automata,
    mat::{EquivalenceCheckResult, Mat},
};

pub mod cfg;

pub struct GrammarMat<'a> {
    pub parser: GrammarParser<'a>,
}

impl<'a> GrammarMat<'a> {
    pub fn new(grammar: &'a Grammar) -> Result<Self, bnf::Error> {
        let parser = grammar.build_parser()?;
        Ok(GrammarMat { parser })
    }

    pub fn from_parser(parser: GrammarParser<'a>) -> Self {
        GrammarMat { parser }
    }
}

impl<'a> Mat for GrammarMat<'a> {
    fn check_membership(&self, word: &str) -> bool {
        let mut tree = self.parser.parse_input(word);
        tree.next().is_some()
    }

    fn check_equivalence(&self, automata: &dyn Automata) -> EquivalenceCheckResult {
        todo!()
    }

    fn get_alphabet(&self) -> String {
        todo!()
    }
}
