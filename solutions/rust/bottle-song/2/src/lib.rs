pub fn recite(start_bottles: u32, take_down: u32) -> String {
    
    let mut bottles = start_bottles as usize;
    let mut recitation = String::new();
    let words = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"];

    for _ in 1..=take_down {

        let wording = if bottles == 1 {
            "bottle"
        } else {
            "bottles"
        };

        let sentence = format!("{} green {} hanging on the wall,\n", {words[bottles]}, {wording});
        let sentence2 = format!("And if one green bottle should accidentally fall,\n");
        recitation.push_str(&sentence);
        recitation.push_str(&sentence);
        recitation.push_str(&sentence2);
        bottles -= 1;
        
        let wording = if bottles == 1 {
            "bottle"
        } else {
            "bottles"
        };

        let sentence3 = format!("There'll be {} green {} hanging on the wall.\n", {words[bottles].to_lowercase()}, {wording});
        

        recitation.push_str(&sentence3);
        recitation.push_str("\n");
    }
    recitation
}
