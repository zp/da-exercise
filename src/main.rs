/* main */
fn main() -> anyhow::Result<()> {
    /* get url from cmdline argument */
    let mut args = pico_args::Arguments::from_env();
    let url: String = args.value_from_str(["-u", "--url"])?;

    /* download document */
    let doc = download_doc(&url)?;

    /* parse document to get grid data */
    let data = parse_doc(&doc)?;

    /* print grid */
    print_grid(&data)?;

    Ok(())
}

/* table data */
struct TableData {
    x: u64,
    y: u64,
    character: String,
}

impl TryFrom<Vec<String>> for TableData {
    type Error = String;

    fn try_from(row: Vec<String>) -> Result<Self, Self::Error> {
        if row.len() != 3 {
            return Err(format!("Expected 3 elements, got {}", row.len()));
        }

        let x = row[0]
            .parse::<u64>()
            .map_err(|e| format!("Failed to parse x: {}", e))?;

        let y = row[2]
            .parse::<u64>()
            .map_err(|e| format!("Failed to parse y: {}", e))?;

        Ok(TableData {
            x,
            y,
            character: row[1].clone(),
        })
    }
}

/* download doc */
fn download_doc(url: &str) -> anyhow::Result<String> {
    let html = ureq::get(url).call()?.body_mut().read_to_string()?;
    Ok(html)
}

/* parse doc */
fn parse_doc(html: &str) -> anyhow::Result<Vec<TableData>> {
    let document = scraper::Html::parse_document(&html);
    let table_selector = scraper::Selector::parse("table").unwrap();
    let row_selector = scraper::Selector::parse("tr").unwrap();
    let cell_selector = scraper::Selector::parse("th, td").unwrap();

    let table = document.select(&table_selector).next().unwrap();

    let mut grid = vec![];

    // get table data, skipping first element since it's the x-char-y table headers
    for row in table.select(&row_selector).skip(1) {
        let cell: Vec<String> = row
            .select(&cell_selector)
            .map(|cell| cell.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        // convert from a vec of strings to a rust struct
        // we assume first element will always be x, second element character, third element y
        let data = TableData::try_from(cell).unwrap();
        grid.push(data);
    }

    Ok(grid)
}

/* print grid */
fn print_grid(grid: &[TableData]) -> anyhow::Result<()> {
    let max_x = grid.iter().map(|d| d.x).max().unwrap_or(0) as usize;
    let max_y = grid.iter().map(|d| d.y).max().unwrap_or(0) as usize;

    let mut grid_print = vec![vec![" ".to_string(); max_x + 1]; max_y + 1];

    for item in grid {
        grid_print[item.y as usize][item.x as usize] = item.character.clone();
    }

    for row in grid_print.iter().rev() {
        println!("{}", row.join(""));
    }

    Ok(())
}
