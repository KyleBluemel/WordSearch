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
                |(dicitonary, selected), _| {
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

#[]