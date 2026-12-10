use dialoguer::{Confirm, FuzzySelect, Input, MultiSelect, Select};

fn main() {
    println!("confirm y/n");
    let _confirmation: bool = Confirm::new()
        .with_prompt("Do you run?")
        .show_default(true)
        .wait_for_newline(true)
        .interact()
        .unwrap();

    let input: String = Input::new().with_prompt("You").interact_text().unwrap();
    println!("{input}");

    println!("select a or b");
    loop {
        let choices = &["OK", "NO"];
        let choice = Select::new().items(choices).default(0).interact().unwrap();
        match choice {
            0 => {
                println!("selected 0:OK.");
                break;
            }
            _ => println!("selected others."),
        }
    }

    println!("fuzzyselect");

    let items = ["python", "R", "Rust", "Ruby", "Ruby on Rails"];
    let selection = FuzzySelect::new()
        .with_prompt("What do you use")
        .items(&items)
        .interact()
        .unwrap();

    println!("You chose: {}", items[selection]);

    println!("multiselect");
    let items = ["Basic", "Extension for VSCode", "Extension for Rust"];
    let selections = MultiSelect::new()
        .item_checked(items[0], true)
        .items(&items[1..])
        .interact()
        .unwrap();

    for i in selections {
        println!("{}", items[i]);
    }
}
