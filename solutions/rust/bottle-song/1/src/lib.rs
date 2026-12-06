pub fn recite(start_bottles: u32, take_down: u32) -> String {
    
    let mut bottles = start_bottles as usize;
    let mut recitation = String::new();
    let words = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"];

    for _ in 1..=take_down {
        let sentence = format!("{} green bottles hanging on the wall,\n", {words[bottles]});
        let sentence2 = format!("And if one green bottle should accidentally fall,\n");
        recitation.push_str(&sentence);
        recitation.push_str(&sentence);
        recitation.push_str(&sentence2);
        bottles -= 1;

        let sentence3 = format!("There'll be {} green bottles hanging on the wall.\n", {words[bottles].to_lowercase()});
        recitation.push_str(&sentence3);
        recitation.push_str("\n");
    }

    recitation


}
