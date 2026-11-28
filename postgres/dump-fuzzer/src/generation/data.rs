use super::model::*;
use hegel::{
    TestCase,
    generators::{self as gs, Generator, PrintableGenerator},
};

#[hegel::composite]
pub(super) fn inserts(tc: &TestCase, table: Table) -> Vec<Statement> {
    let max_rows = if table
        .columns
        .iter()
        .any(|c| c.is_primary_key() && matches!(c.data_type, DataType::Boolean))
    {
        2
    } else {
        12
    };
    let rows = tc.draw(gs::integers::<usize>().max_value(max_rows));
    let mut statements = (0..rows)
        .map(|index| {
            tc.draw(
                row(table.columns.clone(), index).map(|row| Statement::Insert {
                    table: table.name.clone(),
                    row,
                }),
            )
        })
        .collect::<Vec<_>>();
    if !table.has_primary_key() && !statements.is_empty() && tc.draw(gs::booleans()) {
        statements.push(tc.draw(gs::sampled_from(&statements)));
    }
    statements
}

#[hegel::composite]
fn row(tc: &TestCase, columns: Vec<Column>, index: usize) -> Row {
    Row(columns
        .iter()
        .map(|column| tc.draw(value(column, index)))
        .collect())
}

fn value(column: &Column, row: usize) -> gs::BoxedPrintableGenerator<'static, Value> {
    if column.is_serial() {
        if column.is_primary_key() {
            return gs::just(Value::Default).boxed_printable();
        }
        let explicit = if matches!(column.data_type, DataType::SmallSerial) {
            gs::integers::<i16>().map(i64::from).boxed_printable()
        } else {
            gs::integers::<i32>().map(i64::from).boxed_printable()
        };
        return gs::optional(explicit)
            .map(|n| n.map_or(Value::Default, Value::Integer))
            .boxed_printable();
    }
    if column.is_primary_key() {
        return gs::just(match column.data_type {
            DataType::Integer | DataType::BigInt => Value::Integer(row as i64),
            DataType::Text => Value::Text(row.to_string()),
            DataType::Boolean => Value::Boolean(row != 0),
            DataType::SmallSerial | DataType::Serial | DataType::BigSerial => {
                unreachable!("serial keys use DEFAULT")
            }
        })
        .boxed_printable();
    }
    let scalar = match column.data_type {
        DataType::Integer => gs::integers::<i32>()
            .map(|n| Value::Integer(i64::from(n)))
            .boxed_printable(),
        DataType::BigInt => gs::integers::<i64>().map(Value::Integer).boxed_printable(),
        DataType::Text => gs::text()
            .max_size(64)
            .map(|text| Value::Text(text.replace('\0', "")))
            .boxed_printable(),
        DataType::Boolean => gs::booleans().map(Value::Boolean).boxed_printable(),
        DataType::SmallSerial | DataType::Serial | DataType::BigSerial => {
            unreachable!("serial columns return early")
        }
    };
    if column.is_nullable() {
        gs::optional(scalar)
            .map(|value| value.unwrap_or(Value::Null))
            .boxed_printable()
    } else {
        scalar
    }
}
