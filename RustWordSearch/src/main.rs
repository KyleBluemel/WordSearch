mod wordsearch;
mod random_generator;
use wordsearch::Wordsearch;
use random_generator::generate_random_puzzle;


fn main() {
    let result = std::io::read_to_string(std::io::stdin())
                                            .map_err(|error| error.to_string())
                                            .and_then(|input| process_input(&input));
    match result{
        Ok(puzzle) => {
            println!("{}", serde_json::to_string(&puzzle).unwrap_or_else(|_| "{}".to_string()));
        }
        Err(error) => {
            println!("{}", serde_json::json!({"error": error }));
        }
    }
}

fn process_input(input: &str) -> Result<wordsearch::PuzzleResponse, String>{
    let (mode, contents) = input.split_once('\n').ok_or("Invalid request format.")?;

    match mode.trim(){
        "csv" => load_csv(contents).map(|puzzle| puzzle.to_response()),
        "random" =>{
            let values: Vec<usize> = contents
                .lines()
                .map(str::trim)
                .map(str::parse::<usize>)
                .collect::<Result<Vec<usize>, _>>()
                .map_err(|_| "Invalid random generation parameters.")?;
            if values.len() != 3{
                return Err("Expected widht, height, and word count.".to_string());
            }

            generate_random_puzzle(values[0], values[1], values[2])
            .map(|puzzle|puzzle.to_response())
        }
        _ => Err("Unknown request type.".to_string()),
    }
}

fn trim_field(value: &str) -> &str{
    value.trim_matches(|character: char| {
        character.is_whitespace() || character == '"'
    })
}

fn load_csv(csv: &str) -> Result<Wordsearch, String> {
    let rows: Vec<&str> = csv.lines().collect();

    if rows.len() < 3 {
        return Err("CSV must contain dimensions, a word row, and a letters row.".to_string());
    }

    let dimensions: Vec<&str> = rows[0].split(',').map(trim_field).collect();

    if dimensions.len() < 2 {
        return Err("CSV dimensions are incomplete.".to_string());
    }

    let width = dimensions[0].parse::<usize>().map_err(|_| "CSV dimensions must be valid whole numbers.")?;
    let height = dimensions[1].parse::<usize>().map_err(|_| "CSV dimensions must be valid whole numbers.")?;

    if !(1..=50).contains(&width) || !(1..=50).contains(&height){
        return Err("Puzzle dimensions must be between 1 and 50.".to_string());
    }

    let words: Vec<String> = rows[1].split(',').map(trim_field).map(str::to_ascii_lowercase).filter(|word| !word.is_empty()).collect();

    if words.is_empty(){
        return Err("No words were found in the CSV.".to_string());
    }

    let flat_letters: Vec<char> = rows[2].split(',')
                                        .flat_map(|item| item.chars())
                                        .filter(|character| !character.is_whitespace())
                                        .map(|character| character.to_ascii_lowercase())
                                        .collect();
    if flat_letters.len() != width * height {
        return Err(format!("Expected {} letters, but found {}.", width * height, flat_letters.len()));
    }
    let letters: Vec<Vec<char>> = flat_letters.chunks(width).map(|row| row.to_vec()).collect();

    Wordsearch::new(width, height, words, letters)

}