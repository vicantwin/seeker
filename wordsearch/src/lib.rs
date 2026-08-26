use std::path::Path;

#[rustfmt::skip]
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
pub enum Letter {
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Unknown
}

impl std::fmt::Display for Letter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            // playing with chars
            match *self {
                Self::Unknown => 63, // ? char
                _ => *self as u8 + 65,
            } as char
        )
    }
}

impl From<char> for Letter {
    #[rustfmt::skip]
    fn from(value: char) -> Self {
        use Letter::*;
        match value {
            'a' | 'A' => A, 'b' | 'B' => B, 'c' | 'C' => C, 'd' | 'D' => D, 'e' | 'E' => E,
            'f' | 'F' => F, 'g' | 'G' => G, 'h' | 'H' => H, 'i' | 'I' => I, 'j' | 'J' => J,
            'k' | 'K' => K, 'l' | 'L' => L, 'm' | 'M' => M, 'n' | 'N' => N, 'o' | 'O' => O,
            'p' | 'P' => P, 'q' | 'Q' => Q, 'r' | 'R' => R, 's' | 'S' => S, 't' | 'T' => T,
            'u' | 'U' => U, 'v' | 'V' => V, 'w' | 'W' => W, 'x' | 'X' => X, 'y' | 'Y' => Y,
            'z' | 'Z' => Z, _ => Unknown,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Wordsearch {
    pub width: usize,
    pub height: usize,
    pub letters: Vec<Letter>,

    pub letter_index: Option<[Vec<usize>; 26]>,
}

#[rustfmt::skip]
#[derive(Debug, Clone, Copy)]
pub enum Direction {
    N, NE, E, SE,
    S, SW, W, NW,
}

impl Direction {
    pub fn iterator() -> impl Iterator<Item = Direction> {
        use Direction::*;
        [N, NE, E, SE, S, SW, W, NW].iter().copied()
    }
}

impl Wordsearch {
    pub fn new(wordsearch_letters: String) -> Self {
        let lines: Vec<&str> = wordsearch_letters.trim().lines().collect();
        let letters: Vec<Letter> = wordsearch_letters
            .replace("\n", "")
            .chars()
            .map(Letter::from)
            .collect();

        Self {
            width: lines[1].len(),
            height: lines.len(),
            letters,
            letter_index: None,
        }
    }

    pub fn from_path(path: &Path) -> std::io::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(Self::new(text))
    }

    pub fn gen_letter_index(&mut self) {
        if self.letter_index.is_some() {
            return;
        };

        let mut letter_index: Vec<Vec<usize>> = vec![Vec::new(); 26];
        for (i, letter) in self.letters.iter().enumerate() {
            let letter = *letter as usize;
            letter_index[letter].push(i)
        }

        let letter_index: [Vec<usize>; 26] = letter_index
            .try_into()
            .expect("Vector should have 26 elements.");

        self.letter_index = Some(letter_index);
    }

    pub fn get_letter(&self, index: usize) -> Option<Letter> {
        self.letters.get(index).copied()
    }

    fn lookup_direction(&self, from: usize, direction: Direction) -> Option<(Letter, usize)> {
        use Direction::*;
        let row = (from / self.width) + 1;
        let col = (from % self.width) + 1;

        if matches!(direction, W | NW | SW) && col == 1
            || matches!(direction, N | NW | NE) && row == 1
            || matches!(direction, E | NE | SE) && col == self.width
            || matches!(direction, S | SW | SE) && row == self.height
        {
            return None;
        }

        let direction_as_i32: i32 = {
            let width = self.width as i32;
            match direction {
                N => -width,
                NE => -width + 1,
                E => 1,
                SE => width + 1,
                S => width,
                SW => width - 1,
                W => -1,
                NW => -width - 1,
            }
        };

        let index: usize = ((from as i32) + direction_as_i32)
            .try_into()
            .expect("matched and returned impossible cases");

        let letter = self.get_letter(index);
        if let Some(letter) = letter {
            return Some((letter, index));
        }

        None
    }

    pub fn search(&self, word: &str) -> Option<Word> {
        let word_letters: Vec<Letter> = word.chars().map(Letter::from).collect();
        let start_letter = word_letters[0];
        let length = word_letters.len();

        self.letter_index.as_ref()?;

        let appears_in = &self.letter_index.as_ref().unwrap()[start_letter as usize];

        for grid_index in appears_in {
            for dir in Direction::iterator() {
                let mut current_grid_index = *grid_index;
                let mut current_word_index = 1;
                while current_word_index < length {
                    let next_letter = word_letters[current_word_index];
                    if let Some((letter, index)) = self.lookup_direction(current_grid_index, dir) {
                        if letter != next_letter {
                            break;
                        }
                        current_grid_index = index;
                        current_word_index += 1;
                    } else {
                        break;
                    }
                }
                if current_word_index == length {
                    return Some(Word {
                        start_index: *grid_index,
                        length,
                        direction: dir,
                    });
                }
            }
        }

        None
    }
}

#[derive(Debug)]
pub struct Word {
    pub start_index: usize,
    pub length: usize,
    pub direction: Direction,
}
