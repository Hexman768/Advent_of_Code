use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn search_vector(vec: &mut Vec<(i32, i32)>, val: i32) -> bool {
    for entry in vec.iter_mut() {
        if entry.0 == val {
            entry.1 += 1;
            println!("true");
            return true;
        }
    }
    return false;
}

fn main() -> io::Result<()> {
    // open file in read only mode
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);

    let mut id_count: Vec<(i32, i32)> = Vec::new();

    // create list of tuples, [id, count]
    //
    // Iterate over every line in the file and print them as we go
    for line in reader.lines() {
        let line = line?;

        // convert current line to i32
        let id: i32 = line.parse().unwrap();

        //let has_match: bool = search_vector(&mut id_count, id);
        if !search_vector(&mut id_count, id) {
            id_count.push((id, 1));
        }
        //println!("{}", line);
        // check if id already in list, if it is, modify the count in tuple
    }

    println!("{:?}", id_count);

    Ok(())
}
