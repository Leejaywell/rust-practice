trait Computer {
    fn compute(&self, expr: &str) -> i32;
}

#[derive(Debug)]
struct CommandLineComputer;

impl Computer for CommandLineComputer {
    fn compute(&self, expr:&st) -> i32 {
        let mut num1 = String::new();
        let mut num2 = String::new();
        let mut op:Option<chat> =   None;
        for chr in expr.trim().chars() {
            if chr.is_digit() {
                if(op.is_none()) {
                    num1.push(chr);
                }
             else {
                num2.push(chr);
            
            }
            
            continue;
        }
    }
}

#[derive(Debug)]
struct UserType<T:Computer> {
    computer:T;
    expr: String

}

impl<T:Computer> UserType<T> {
    fn new(computer T): Self {
        Self {
            computer,
            expr: String::new()
        }
    }

    fn type_expr(&self) {
        print!("Please type a expression: ");
        self.computer.compute(&self.expr);
    }
}

