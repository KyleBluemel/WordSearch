use crate:: wordsearch::Wordsearch;
use std::collections::HashSet;

pub fn load_dictionary(
    width: usize,
    height: usize,
) -> Result<Vec<String>, String>{
    let biggest_possible = width.max(height);

    let contents = std::fs::read_to_string("Data/words_alpha.txt").map_err(|error| format!("Could not load dictionary: {}", error))?;

    let words: Vec<String> = contents.lines().map(str::trim).map(str::to_ascii_lowercase).filter(|word| {
        let length = word.chars().count();

        length > 3 && length <= biggest_possible}).collect();
    
    if words.is_empty(){
        return Err("Dictionary contains no usable words.".to_string());
    }

    Ok(words)
}

pub fn generate_words(
    dictionary: &[String],
    number_of_words: usize,
) -> Result<Vec<String>, String>{
    if number_of_words > dictionary.len(){
        return Err("Not enough dictionary words available.".to_string());
    }
    
    let words: Vec<String> = (0..number_of_words).scan(
                (dictionary, Vec::<usize>::new()),
                |(dictionary, selected), _| {
                    let available: Vec<usize> = (0..dictionary.len())
                        .filter(|index| !selected.contains(index))
                        .collect();

                    let index = available[fastrand::usize(..available.len())];

                    selected.push(index);

                    Some(dictionary[index].clone())
                },
    )
    .collect();

    Ok(words)
}

pub fn create_empty_grid(
    width: usize,
    height: usize,
) -> Vec<Vec<char>>{
    vec![vec![' '; width]; height]
}

pub fn place_word(
    grid: &[Vec<char>],
    word: &str,
) -> Option<Vec<Vec<char>>>{
    let height = grid.len();
    let width = grid.first()?.len();
    let characters: Vec<char> = word.chars().collect();

    if characters.is_empty() || characters.len() > width.max(height){
        return None;
    }

    let directions: [(isize, isize); 8] = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1),           (0, 1),
        (1, -1), (1, 0), (1, 1),
    ];
    (0..1000).find_map(|_| {
        let start_row = fastrand::usize(..height) as isize;
        let start_col = fastrand::usize(..width) as isize;
        let (row_step, col_step) = directions[fastrand::usize(..directions.len())];

        let positions: Vec<(usize, usize, char)> = characters.iter().enumerate().map(|(index, character)|{
            (
                start_row + index as isize * row_step,
                start_col + index as isize * col_step,
                *character,
            )
        })
        .filter_map(|(row, col, character)|{
            (row >= 0 && col >= 0
            && row < height as isize && col < width as isize)
            .then_some((row as usize, col as usize, character))
        })
        .collect();
    if positions.len() != characters.len(){
        return None;
    }

    let fits = positions.iter().all(|(row, col, character)|{
        grid[*row][*col] == ' ' || grid[*row][*col] == *character
    });

    fits.then(|| {
        grid.iter()
            .enumerate()
            .map(|(row_index, row)| {
                row.iter()
                    .enumerate()
                    .map(|(col_index, old_character)| {
                        positions
                            .iter()
                            .find(|(r, c, _)| {
                                *r == row_index && *c == col_index
                            })
                            .map(|(_, _, character)| *character)
                            .unwrap_or(*old_character)
                    })
                    .collect()
            })
            .collect()
    })
})
}

pub fn create_letter_list(
    width: usize,
    height: usize,
    words: &[String],
) -> Result<Vec<Vec<char>>, String> {
    let biggest_word = words.iter().map(|word| word.chars().count()).max().unwrap_or(0);

    let grid = (0..=biggest_word).rev().try_fold(
        create_empty_grid(width, height),
        |grid, length| {
            words.iter().filter(|word| word.chars().count() == length)
            .try_fold(grid, |grid, word|{
                place_word(&grid, word).ok_or_else(|| {
                    format!("Could not place word: {}", word)
                })
            })
        },
    );
    grid
}

pub fn fill_empty_spaces(
    grid: &[Vec<char>],
    dictionary: &HashSet<String>,
    words: &[String],
) -> Result<Vec<Vec<char>>, String> {
    let allowed_words: HashSet<String> = words.iter().cloned().collect();

    let biggest_word = dictionary
        .iter()
        .map(|word| word.len())
        .max()
        .unwrap_or(0);

    grid.iter()
        .enumerate()
        .try_fold(Vec::new(), |result: Vec<Vec<char>>, (row_index, row)| {
            let new_row = row.iter()
                .enumerate()
                .try_fold(
                    Vec::new(),
                    |new_row: Vec<char>, (col_index, character)| -> Result<Vec<char>, String> {
                        if *character != ' ' {
                            return Ok([new_row, vec![*character]].concat());
                        }

                        let safe_letters: Vec<char> = ('a'..='z')
                            .filter(|letter| {
                                let candidate_grid: Vec<Vec<char>> = grid
                                    .iter()
                                    .enumerate()
                                    .map(|(r, original_row)| {
                                        if r < row_index {
                                            result[r].clone()
                                        } else if r == row_index {
                                            [
                                                new_row.clone(),
                                                vec![*letter],
                                                original_row[col_index + 1..].to_vec(),
                                            ]
                                            .concat()
                                        } else {
                                            original_row.clone()
                                        }
                                    })
                                    .collect();

                                !has_unwanted_word(
                                    &candidate_grid,
                                    row_index,
                                    col_index,
                                    dictionary,
                                    &allowed_words,
                                    biggest_word,
                                )
                            })
                            .collect();

                        let replacement = safe_letters
                            .get(fastrand::usize(..safe_letters.len().max(1)))
                            .copied()
                            .ok_or_else(|| {
                                format!(
                                    "No safe letter found at row {}, column {}.",
                                    row_index, col_index
                                )
                            })?;

                        Ok([new_row, vec![replacement]].concat())
                    },
                )?;

            Ok([result, vec![new_row]].concat())
        })
}

pub fn generate_random_puzzle(
    width: usize,
    height: usize,
    number_of_words: usize,
) -> Result<Wordsearch, String>{
    if !(1..=50).contains(&width) || !(1..=50).contains(&height){
        return Err("Puzzle dimensions must be between 1 and 50.".to_string());
    }

    let dictionary = load_dictionary(width, height)?;
    let words = generate_words(&dictionary, number_of_words)?;
    let grid = create_letter_list(width, height, &words)?;
    let dictionary_set: HashSet<String> = dictionary.iter().cloned().collect();
    let filled_grid = fill_empty_spaces(&grid, &dictionary_set, &words,)?;

    Wordsearch::new(width, height, words, filled_grid)
}

fn has_unwanted_word(
    grid: &[Vec<char>],
    row: usize,
    col: usize,
    dictionary: &HashSet<String>,
    allowed_words: &HashSet<String>,
    biggest_word: usize,
) -> bool {
    let height = grid.len();
    let width = grid[0].len();

    let directions: [(isize, isize); 8] = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1),           (0, 1),
        (1, -1), (1, 0), (1, 1),
    ];

    directions.iter().any(|&(row_step, col_step)| {
        (4..=biggest_word).any(|length| {
            (0..length).any(|offset| {
                let start_row = row as isize - offset as isize * row_step;
                let start_col = col as isize - offset as isize * col_step;

                let end_row = start_row + (length as isize - 1) * row_step;
                let end_col = start_col + (length as isize - 1) * col_step;

                let in_bounds =
                    start_row >= 0
                    && start_col >= 0
                    && end_row >= 0
                    && end_col >= 0
                    && start_row < height as isize
                    && end_row < height as isize
                    && start_col < width as isize
                    && end_col < width as isize;

                if !in_bounds {
                    return false;
                }

                let candidate: String = (0..length)
                    .map(|index| {
                        let r = start_row + index as isize * row_step;
                        let c = start_col + index as isize * col_step;

                        grid[r as usize][c as usize]
                    })
                    .collect();

                dictionary.contains(&candidate)
                    && !allowed_words.contains(&candidate)
            })
        })
    })
}