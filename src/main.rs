fn main() {
    println!("Hello, world!");

    let tuple = ("Jay", 18);
    println!("{} is {} years old!!", tuple.0, tuple.1);

    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("{:?}", arr);

    let slice: &[i32] = &arr[1..=3];
    println!("{:#?}", slice);
    //
    // let user = User {
    //     id: String::from("1"),
    //     name: String::from("Jay"),
    //     gender: Gender::MALE,
    // };
    // println!("{:#?}", user);
    //
    let user1 = User::new(String::from("2"), String::from("Lee"), Gender::MALE);
    user1.print();
    User::print(&user1);
}

#[derive(Debug)]
struct User {
    id: String,
    name: String,
    gender: Gender,
}

impl User {
    fn new(id: String, name: String, gender: Gender) -> User {
        Self { id, name, gender }
    }

    fn print(&self) {
        println!("{:#?}", self);
    }
}
#[derive(Debug)]
enum Gender {
    MALE,
    FEMALE,
}
