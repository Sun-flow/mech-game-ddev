//! Writing a Markdown table: every table of the balance report and the
//! table of `ladder` are written through [`Table`], and the report's CSV
//! file through [`csv_line`].

use std::fmt::{Display, Write as _};

/// The cells of one row from values of any types that can be printed:
/// `cells![name, count, percent]`.
macro_rules! cells {
    ($($cell:expr),* $(,)?) => {
        vec![$($cell.to_string()),*]
    };
}
pub(super) use cells;

/// A Markdown table being written: the line of headings and the line of
/// dashes under it, then one line per row.
pub struct Table {
    text: String,
}

impl Table {
    /// A table with one column per heading.
    pub fn new<H: Display>(headings: impl IntoIterator<Item = H>) -> Table {
        let headings: Vec<String> = headings.into_iter().map(|h| h.to_string()).collect();
        let mut table = Table {
            text: String::new(),
        };
        table.row(&headings);
        table.row(headings.iter().map(|_| "---"));
        table
    }

    /// A table whose first column holds each row's name and has no heading
    /// (`| |`), followed by one column per heading.
    pub fn with_row_names<H: Display>(headings: impl IntoIterator<Item = H>) -> Table {
        let headings: Vec<String> = headings.into_iter().map(|h| h.to_string()).collect();
        let mut table = Table {
            text: String::from("| "),
        };
        table.row(&headings);
        table.row(std::iter::once("---").chain(headings.iter().map(|_| "---")));
        table
    }

    /// Adds one row: `| a | b |`. A cell without text keeps both its spaces.
    pub fn row<C: Display>(&mut self, cells: impl IntoIterator<Item = C>) {
        self.text.push('|');
        for cell in cells {
            let _ = write!(self.text, " {cell} |");
        }
        self.text.push('\n');
    }

    /// The table alone, ending with its last row's line.
    pub fn into_text(self) -> String {
        self.text
    }

    /// Appends the table to `out`, with an empty line after it.
    pub fn write_to(self, out: &mut String) {
        out.push_str(&self.text);
        out.push('\n');
    }
}

/// One line of a CSV file: the cells with commas between them.
pub fn csv_line<C: Display>(cells: impl IntoIterator<Item = C>) -> String {
    let cells: Vec<String> = cells.into_iter().map(|cell| cell.to_string()).collect();
    cells.join(",") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_is_its_headings_a_line_of_dashes_and_its_rows() {
        let mut table = Table::new(["Kind", "Wins"]);
        table.row(cells!["chaff", 3]);
        table.row(cells!["", 0]);
        let mut out = String::from("before\n");
        table.write_to(&mut out);
        assert_eq!(
            out,
            "before\n| Kind | Wins |\n| --- | --- |\n| chaff | 3 |\n|  | 0 |\n\n"
        );
    }

    #[test]
    fn a_table_with_row_names_has_no_heading_over_them() {
        let mut table = Table::with_row_names(["Str", "Mean"]);
        table.row(cells!["Str", 50, 50]);
        let mut out = String::new();
        table.write_to(&mut out);
        assert_eq!(
            out,
            "| | Str | Mean |\n| --- | --- | --- |\n| Str | 50 | 50 |\n\n"
        );
    }

    #[test]
    fn a_csv_line_joins_its_cells_with_commas() {
        assert_eq!(csv_line(cells!["matrix", 1, 'A']), "matrix,1,A\n");
    }
}
