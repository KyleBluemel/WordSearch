use serde::Serialize;

pub struct Wordsearch {
    pub width: usize,
    pub height: usize,
    pub words: Vec<String>,
    pub letters: Vec<Vec<char>>,
    pub solution: Vec<Vec<Vec<usize>>>,
}

#[derive(Serialize)]
pub struct PuzzleResponse {
    pub width: usize,
    pub height: usize,
    pub words: Vec<String>,
    pub letters: Vec<String>,
    pub solution: Vec<Vec<Vec<usize>>>,
}

impl Wordsearch {
    pub fn new(
        width: usize,
        height: usize,
        words: Vec<String>,
        letters: Vec<Vec<char>>,
    ) -> Result<Self, String>{
        if letters.len() != height || letters.iter().any(|row| row.len() != width){
            return Err("Invalid puzzle dimensions.".to_string());
        }

        let solution = words.iter().map(|word| find_word(&letters, width, height, word)).collect();

        Ok(Self {width, height, words, letters, solution})
    }

    pub fn check_letter_length(&self) -> bool{
        self.letters.len() == self.height && self.letters.iter().all(|row| row.len() == self.width)
    }

    pub fn check_search(&self, word: &str) -> Vec<Vec<usize>>{
        find_word(&self.letters, self.width, self.height, word)
    }

    pub fn solve_puzzle(&self) -> Vec<Vec<Vec<usize>>>{
        self.words.iter().map(|word| self.check_search(word)).collect()
    }

    pub fn to_response(&self) -> PuzzleResponse {
        PuzzleResponse{
            width: self.width,
            height: self.height,
            words: self.words.clone(),
            letters: self.letters.iter().map(|row| row.iter().collect()).collect(),
            solution: self.solution.clone()
        }
    }
}


fn find_word(
    letters: &[Vec<char>],
    width: usize,
    height: usize,
    word: &str,
) ->Vec<Vec<usize>>{
    let characters: Vec<char> = word.chars().collect();

    if characters.is_empty(){
        return Vec::new();
    }

    let directions: [(isize, isize); 8] = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1),           (0, 1),
        (1, -1), (1, 0), (1, 1),
    ];

    (0..height).find_map(|row| {
        (0..width).find_map(|col| {
            directions.iter().find_map(|(row_step, col_step)| {
                let positions: Vec<(isize, isize)>= (0..characters.len()).map(|index|{
                    (
                        row as isize + index as isize * row_step,
                        col as isize + index as isize * col_step,
                    )
            }).collect();
                let matches = positions.iter().zip(characters.iter()).all(|(&(r, c), character)|{
                    r >= 0 && c >= 0 &&
                    r < height as isize && c < width as isize &&
                    letters[r as usize][c as usize] == *character
                });

                matches.then(|| {
                    positions.into_iter().map(|(r, c)| vec![r as usize, c as usize]).collect()
                })
            })
        })
    }).unwrap_or_default()
}