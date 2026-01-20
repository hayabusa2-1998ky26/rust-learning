use std::io;

fn main () {
    let mut vec1 = vec!(String::from(""); 3);

    for i in 0..3 {
        let mut inputter = String::new();
        io::stdin().read_line(&mut inputter).expect("Failed");
        vec1[i] = inputter
    }

    let mut putter = String::new();

    for i in 0..3 {
        putter = putter + &(vec1[i].trim());
        
        if i < 2 {
            putter = putter + "/"
        }
    }

    println!("{putter}");
}
