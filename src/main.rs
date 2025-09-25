const SIZE: usize = 8;
const STEPS: [(i32, i32); 8] = [
    (1, 2),
    (1, -2),
    (-1, 2),
    (-1, -2),
    (2, 1),
    (2, -1),
    (-2, 1),
    (-2, -1),
];

fn main() {
    for r in 0..SIZE {
        for c in 0..SIZE {
            let mut board = [[false; SIZE]; SIZE];
            let mut path = Vec::with_capacity(SIZE * SIZE);
            if get_solution(r, c, 1, &mut board, &mut path) {
                for position in &path {
                    print!("| {}{} ", num_to_excel_column(position.0 + 1), position.1 + 1);
                }
                println!("\n---------------------------------------------");
            } else {
                println!("no solution");
            }
        }
    }    
}

fn get_solution(r: usize, c: usize, step: usize, board: &mut [[bool; SIZE]; SIZE], path: &mut Vec<(usize, usize)>) -> bool {
    board[r][c] = true;
    path.push((r, c));

    if step == SIZE * SIZE { return true; }

    let mut moves: Vec<(usize, usize, usize)> = STEPS.iter().filter_map(|(sr, sc)| {
        let nr = r as i32 + sr;
        let nc = c as i32 + sc;
        
        if nr >= 0 && nr < SIZE as i32 && nc >= 0 && nc < SIZE as i32 && !board[nr as usize][nc as usize] {
            let np = get_next_move_possibilities(nr as usize, nc as usize, board);
            return Some((np, nr as usize, nc as usize));
        }
        None

    }).collect();

    moves.sort_unstable_by_key(|m| m.0);

    for (_, nr, nc) in moves {
        if get_solution(nr, nc, step + 1, board, path) { return true; }
    }

    board[r][c] = false;
    path.pop();
    false
}

fn get_next_move_possibilities(r: usize, c: usize, board: &[[bool; SIZE]; SIZE]) -> usize {
    let count = STEPS.iter().filter(|(sr, sc)| {
        let nr = r as i32 + sr;
        let nc = c as i32 + sc;

        nr >= 0 && nr < SIZE as i32 && nc >= 0 && nc < SIZE as i32 && !board[nr as usize][nc as usize]
    }).count();

    if count > 0 { count } else { 9 }
}

fn num_to_excel_column(mut n: usize) -> String {
    let mut result = String::new();

    while n > 0 {
        n -= 1;
        let remainder = n % 26;
        result.insert(0, (b'A' + remainder as u8) as char);
        n /= 26;
    }

    result
}