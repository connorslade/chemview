use std::{borrow::Cow, collections::HashMap, iter, mem};

use anyhow::{Context, Result};

use crate::chemistry::cif::parser::{Parser, SplitItems};

mod meta;
mod parser;
pub use self::meta::OwnedMetadata;

#[derive(Debug)]
pub struct CrystallographicFile<'a> {
    pub blocks: HashMap<&'a str, Block<'a>>,
}

#[derive(Debug)]
pub struct Block<'a> {
    pub name: &'a str,
    pub properties: HashMap<&'a str, Cow<'a, str>>,
    pub tables: Vec<Table<'a>>,
}

#[derive(Debug)]
pub struct Table<'a> {
    pub columns: Vec<&'a str>,
    pub data: Vec<Vec<Cow<'a, str>>>,
}

impl<'a> CrystallographicFile<'a> {
    pub fn parse(source: &'a str) -> Result<Self> {
        let mut parser = Parser::new(source);
        let mut blocks = HashMap::new();

        let Some(mut name) = parser.next_block() else {
            return Ok(Self { blocks });
        };

        let mut properties = HashMap::new();
        let mut tables = Vec::new();

        while let Some(next) = parser.next() {
            if let Some(next_name) = next.strip_prefix("data_") {
                let block = Block {
                    name,
                    properties: mem::take(&mut properties),
                    tables: mem::take(&mut tables),
                };
                blocks.insert(name, block);

                name = next_name;
                continue;
            }

            if next == "loop_" {
                tables.push(Table::parse(&mut parser)?);
            } else if let Some(property) = next.strip_prefix('_') {
                let mut parts = SplitItems::new(property);
                let name = parts.next().context("Empty property line")?;
                let value = (parts.next().map(Cow::Borrowed))
                    .or_else(|| parser.next_value().map(Cow::Owned))
                    .context("No property value")?;
                properties.insert(name, value);
            }
        }

        blocks.insert(
            name,
            Block {
                name,
                properties,
                tables,
            },
        );

        Ok(Self { blocks })
    }
}

impl<'a> Table<'a> {
    fn parse(parser: &mut Parser<'a>) -> Result<Self> {
        let columns = iter::from_fn(|| parser.read_table_heading()).collect::<Vec<_>>();
        let data = iter::from_fn(|| parser.read_table_value(columns.len())).collect::<Vec<_>>();
        Ok(Self { columns, data })
    }
}

impl<'a> Block<'a> {
    pub fn table_view<const N: usize>(&self, fields: [&str; N]) -> Option<Vec<[&Cow<'a, str>; N]>> {
        'outer: for table in self.tables.iter() {
            let mut index = [0; N];
            for (field, index) in fields.iter().zip(index.iter_mut()) {
                match table.columns.iter().position(|c| c == field) {
                    Some(found) => *index = found,
                    None => continue 'outer,
                }
            }

            return Some(table.data.iter().map(|d| index.map(|i| &d[i])).collect());
        }

        None
    }
}
