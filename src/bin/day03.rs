use advent_of_code_2026::grids::{Grid, Point};

// --- Day 3: Foggy Forest ---

fn main() {
    let grid = Grid::read(std::io::stdin().lock()).unwrap();

    let number_of_squares = part_one(&grid);
    println!("Number of squares: {}", number_of_squares);

    let number_of_squares_part_two = part_two(&grid);
    println!("Number of rotated squares: {}", number_of_squares_part_two);
}

fn part_one(grid: &Grid) -> usize {
    let mut number_of_squares = 0;

    // Scan whole grid for trees
    for y in 0..grid.height()-1 {
        for x in 0..grid.width()-1 {
            let point_top_left = Point { x: x as i32, y: y as i32 };
            // For each tree, find all rectangles where it is the top-left corner
            if grid.get(point_top_left) == Some('#') {
                for x2 in x+1..grid.width() {
                    let point_top_right = Point { x: x2 as i32, y: y as i32 };
                    if grid.get(point_top_right) == Some('#') {
                        let y2 = y + (x2-x);

                        let point_bottom_left = Point { x: x as i32, y: y2 as i32 };
                        let point_bottom_right = Point { x: x2 as i32, y: y2 as i32 };
                        if grid.get(point_bottom_left) == Some('#') && grid.get(point_bottom_right) == Some('#') {
                            number_of_squares += 1;
                        }
                    }
                }
            }
        }
    }
    number_of_squares
}

fn part_two(grid: &Grid) -> usize {
    // Placeholder implementation for part two
    let mut number_of_squares = 0;

    // Scan whole grid for trees
    for y in 0..grid.height()-1 {
        for x in 0..grid.width()-1 {
            let point_top_left = Point { x: x as i32, y: y as i32 };
            // For each tree, find all rectangles where it is the top-left corner
            if grid.get(point_top_left) == Some('#') {
                for x2 in x+1..grid.width() {
                    for y2 in y..grid.height() {
                        let point_top_right = Point { x: x2 as i32, y: y2 as i32 };
                        let difference_vector_right = point_top_right - point_top_left;
                        if grid.get(point_top_right) == Some('#') {
                            let difference_vector_down = difference_vector_right.rotate_cw();
                            let point_bottom_left = point_top_left + difference_vector_down;
                            let point_bottom_right = point_top_right + difference_vector_down;
                            if grid.get(point_bottom_left) == Some('#') && grid.get(point_bottom_right) == Some('#') {
                                number_of_squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    number_of_squares
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};
    use advent_of_code_2026::grids::Grid;

    #[test]
    fn part_one_matches_example() {
        let grid = Grid::read("#.#.#\n.....\n#.#.#\n.....\n#.#.#".as_bytes()).unwrap();

        assert_eq!(part_one(&grid), 5);
    }

    #[test]
    fn part_two_matches_example() {
        let grid6 = Grid::read(
            "..#....\n\
            ....#..\n\
            .#....#\n\
            ...#...\n\
            #....#.\n\
            ..#....\n\
            ....#..".as_bytes()).unwrap();

        let grid196 = Grid::read(
            "#######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######".as_bytes()).unwrap();

        assert_eq!(part_two(&grid6), 6);
        assert_eq!(part_two(&grid196), 196);
    }
}