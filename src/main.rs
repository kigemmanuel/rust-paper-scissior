
use std::io;

#[derive(Debug)]
struct Player {
    name: String,
    win: u32,
    lose: u32,
    score: i32
}

fn main () {
    println!("Welcome to Rust Rock Paper Scissors!");
    println!("Enter your name: ");

    let mut user: Player = Player { name: String::new(), win: 0, lose: 0, score: 0 };
    
    let mut pc: Player = Player { name: String::from("PC"), win: 0, lose: 0, score: 0 };

    io::stdin().read_line(&mut user.name).expect("Error");
    user.name = user.name.trim().to_string();


    play(&mut user, &mut pc);
}

fn play (user: &mut Player, pc: &mut Player) {
    loop {
        println!("\nHi {}, type: 0 or Rock, 1 or Paper, 2 or Scissor, And 9 to quit!", user.name);
    
        let mut input: String = String::new();
        io::stdin().read_line(&mut input).expect("Error");
        
        let user_input: i32 = match input.trim().to_lowercase().as_str() {
            "0" | "rock" => 0,
            "1" | "paper" => 1,
            "2" | "scissor" => 2,
            "9" => {
                let winner: String = if user.score > pc.score {
                    format!("User '{}' wins", user.name)
                } else if user.score < pc.score {
                    String::from("PC wins")
                } else {
                    String::from("No Winners")
                };

                println!("{:#?} {:#?}", pc, user);
                println!("-- FINISHED --");
                println!("Result: {}", winner);
                break;
            },
            _ => {
                println!("Invalid input, try again!");
                continue;
            }
        };
        let pc_input: i32 = generate_pc_input(user_input);
    
        let result: i32 = (3 + user_input - pc_input) % 3;
        match result {
            0 => println!("Draw"),
            1 => {
                println!("User win");
                update_score(user, pc);
            },
            2 => {
                println!("PC win");
                update_score(pc, user);
            },
            _ => unreachable!(),
        }
    
        println!("PC => Win: {:?} Loss: {:?}", pc.win, pc.lose);
        println!("'{}' => Win: {:?} Loss: {:?}", user.name, user.win, user.lose);
    }
}

fn generate_pc_input (user_input: i32) -> i32 {
    // Make pc always win but lose if user pick scissor
    let pc_input: i32 = match user_input {
        0 => 1,
        1 => 2,
        2 => 1,
        _ => 9,
    };

    return  pc_input;
}

fn update_score (winner: &mut Player, loser: &mut Player) {
    winner.win += 1;
    loser.lose += 1;
    winner.score += 1;
    loser.score -= 1;
}
