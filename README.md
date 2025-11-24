# Rust  学习

# **一、基础**

## **1、基本类型**

- 整数类型：`i8`, `i16`, `i32`, `i64`, `i128` , `isize`, `u8`, `u16`, `u32`, `u64`, `u128`, `usize`
- 浮点类型：`f32`, `f64`
- 布尔类型：`bool`（`true`/`false`）
- 字符类型：`char`（Unicode 字符）
- 单元类型：`()`

```rust
标量类型

// 整数类型
let x: i32 = -42;      // 有符号整数
let y: u64 = 100;      // 无符号整数
let z: isize = -10;    // 架构相关整数

// 浮点类型
let float: f32 = 3.14;
let double: f64 = 2.71828;

// 布尔类型
let is_active: bool = true;

// 字符类型
let letter: char = 'A';
let emoji: char = '🚀';


```

## **2、变量**

- 默认不可变：`let x = 5;`
- 可变变量：`let mut x = 5;`
- 变量隐藏：`let x = 5; let x = x + 1;`
- 常量：`const MAX_POINTS: u32 = 100_000;`

  ```rust
  // 可变变量
  let mut version = "2025";
  version = "2026";  // 允许修改
  
  // 类型注解
  let count: i32 = 42;
  let size: f64 = 3.14;
  
  // 常量
  const MAX_POINTS: u32 = 100_000;
  
  // 隐藏（Shadowing）
  let spaces = "   ";
  let spaces = spaces.len(); // 允许重用变量名
  ```
  
  

## **3、复杂类型**

- 元组：`let tup: (i32, f64, u8) = (500, 6.4, 1);`

- 数组：`let a: [i32; 5] = [1, 2, 3, 4, 5];`

- 切片：`&[i32]`, `&str`

- 字符串：`String`, `&str`

- 结构体：`struct User { username: String, ... }`

- 枚举：`enum IpAddrKind { V4, V6 }`

  ```rust
  
  复合类型
  
  // 元组
  let person: (&str, i32, bool) = ("Alice", 30, true);
  let (name, age, employed) = person;  // 解构
  let name = person.0;  // 索引访问
  
  // 数组
  let numbers: [i32; 5] = [1, 2, 3, 4, 5];
  let first = numbers[0];
  let zeros = [0; 10];  // 10个0的数组
  
  // 切片
  let slice = &numbers[1..4];  // [2, 3, 4]
  ```

  

## **4、流程控制**

- `if`/`else`：`if condition { ... } else { ... }`

- `loop`：无限循环，使用**`break`**退出

- `while`：`while condition { ... }`

- `for`：`for element in collection { ... }`

- `match`：模式匹配

  ```rust
  fn main() {
    let number = 7;
    // if表达式
    if number < 5 {
      println!("条件为真");
    } else {
      println!("条件为假");
    }
  
    // if可以在let语句中使用
    let result = if number > 0 { "正数" } else { "负数" };
  
    // 模式匹配（更强大的switch/case）
    match number {
      1 => println!("一"),
      2 | 3 | 5 | 7 => println!("质数"),
      4..=10 => println!("4到10之间"),
      _ => println!("其他"),
    }
  
  }
  
  fn main() {
    // loop循环（无限循环）
    let mut count = 0;
    loop {
      count += 1;
      if count == 5 {
        break;
      }
    }
    let result = loop { break 42; };  // 从循环返回值
    // while循环
    while count < 10 {
      count += 1;
    }
  
    // for循环遍历集合
    let numbers = [10, 20, 30, 40, 50];
    for element in numbers.iter() {
      println!("值为: {}", element);
    }
  
    // 范围迭代
    for number in 1..4 {  // 1, 2, 3
      println!("{}", number);
    }
  ```

  

## **5、所有权**

- 规则：每个值有唯一所有者；所有者离开作用域，值被丢弃
- 移动：`let s2 = s1;` （s1 不再有效）
- 克隆：`let s2 = s1.clone();`

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;  // 所有权移动
    // println!("{}", s1); // 报错：s1 已无效
    println!("s2 = {}", s2);
}

//借用 (引用)
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {}, r2 = {}", r1, r2);

    let r3 = &mut s;
    r3.push_str(", world");
    println!("r3 = {}", r3);
}
```



## **6、引用和生命周期**

- 不可变引用：`&T`
- 可变引用：`&mut T`
- 借用规则：同时只能有一个可变引用或多个不可变引用
- 生命周期：`'a`，确保引用有效

案例：

```rust
use std::collections::HashMap;

fn main() {
    let query = String::from("name=Venus&age=24&hobby=coding");
    let qp = QueryParser::from_string(query.clone());
    println!("params: {:#?}", qp);

    let qp2 = EnhancedQueryParser::from_string(&query);
    println!("params: {:#?}", qp2);
    let name = qp2.params.get("name").unwrap();
    println!("name: {}", name);
}

#[derive(Debug)]
struct QueryParser {
    query: String,
    params: HashMap<String, String>
}

impl QueryParser {
    fn from_string(query: String) -> Self {
        // name=value&name=value
        let params: HashMap<String, String> = query.split("&")
            .map(|item| {
                let mut parts = item.split("=");
                let key = String::from(parts.next().expect("no key"));
                let value = String::from(parts.next().unwrap());
                (key, value)
            })
            .collect();

        Self {
            query,
            params,
        }
    }
}

#[derive(Debug)]
struct EnhancedQueryParser<'a> {
    query: &'a str,
    params: HashMap<&'a str, &'a str>
}

impl<'a> EnhancedQueryParser<'a> {
    fn from_string(query: &'a str) -> Self {
        let params: HashMap<&'a str, &'a str>  = query.split("&")
            .map(|kv| {
                let mut parts = kv.split("=");
                (
                    parts.next().unwrap(),
                    parts.next().unwrap()
                )
            })
            .collect();

        Self {
            query,
            params
        }
    }
}
```

## 7、特征 Trait

- 定义共享行为的接口：

  ```rust
  trait Summary {
      fn summarize(&self) -> String;
      fn default_behavior(&self) -> String {
          String::from("默认实现")
      }
  }
  ```
- 为类型实现特征：

  ```rust
  impl Summary for NewsArticle {
      fn summarize(&self) -> String {
          format!("{}, by {}", self.headline, self.author)
      }
  }
  ```
- 特征约束：`fn notify<T: Summary>(item: &T) { ... }`
- 多重约束：`fn notify<T: Summary + Display>(item: &T) { ... }`
- where 子句：

  ```rust
  fn some_function<T, U>(t: &T, u: &U) -> i32
      where T: Display + Clone,
            U: Clone + Debug
  { ... }
  ```
- 特征对象：`Box<dyn Summary>`
- 关联类型：

  ```rust
  trait Iterator {
      type Item;
      fn next(&mut self) -> Option<Self::Item>;
  }
  ```
- 默认类型参数：`trait Add<RHS=Self> { ... }`
- 完全限定语法：`<Type as Trait>::function()`
- 超特征：`trait OutlinePrint: Display { ... }`
- 孤儿规则：只能为当前 crate 中的类型实现当前 crate 中的特征
- 对象安全
  对象安全的 trait 可以是 [trait对象](https://rustwiki.org/zh-CN/reference/types/trait-object.html)的底层 trait。如果 trait 符合以下限定条件（在 [RFC 255](https://github.com/rust-lang/rfcs/blob/master/text/0255-object-safety.md) 中定义），则认为它是*对象安全的(object safe)*：
  - 所有的超类trait [supertraits](https://rustwiki.org/zh-CN/reference/items/traits.html#supertraits) 也必须也是对象安全的。
  - 超类trait 中不能有 `Sized`。也就是说不能有 `Self: Sized`约束。
  - 它必须没有任何关联常量。
  - 所有关联函数必须可以从 trait对象调度分派，或者是显式不可调度分派：
    - 可调度分派函数要求：
      - 不能有类型参数（尽管生存期参数可以有）
      - 作为方法时，`Self` 只能出现在[方法](https://rustwiki.org/zh-CN/reference/items/associated-items.html#methods)的接受者(receiver)的类型里，其它地方不能使用 `Self`。
      - 方法的接受者的类型必须是以下类型之一：
        - `&Self` (例如：`&self`)
        - `&mut Self` (例如：`&mut self`)
        - `Box<Self>`
        - `Rc<Self>`
        - `Arc<Self>`
        - `Pin<P>` 当 `P` 是上面类型中的一种
      - 没有 `where Self: Sized`约束（即接受者的类型 `Self`(例如：`self`) 不能有 `Sized`约束）。
    - 显式不可调度分派函数要求：
      - 有 `where Self: Sized`约束（即接受者的类型 `Self`(例如：`self`) 有 `Sized`约束）。

## 8、练习1：简单计算器

```rust
use std::io::Write;
use std::io;

fn main() {
    let mut typer = UserTyper::new(CommandLineComputer);

    loop {
        typer.type_expr();
        println!("Result: {}", typer.compute());
    }
}

trait Computer {
    fn compute(&self, expr: &str) -> i32;
}

struct CommandLineComputer;

impl Computer for CommandLineComputer {
    fn compute(&self, expr: &str) -> i32 {
        let mut num1 = String::new();
        let mut num2 = String::new();
        let mut op: Option<char> = None;
        for chr in expr.trim().chars() {
            if chr.is_digit(10) {
                if op.is_none() {
                    num1.push(chr);
                } else {
                    num2.push(chr);
                }

                continue;
            }

            match chr {
                '+' | '-' | '*' | '/' if op.is_none() => op = Some(chr),
                _ if chr.is_whitespace() => continue,
                _ => panic!("Invalid character: {}", chr)
            }
        }

        if num1.is_empty() || num2.is_empty() || op.is_none() {
            panic!("Invalid expression: {}", expr);
        }

        let num1 = num1.parse::<i32>().unwrap();
        let num2 = num2.parse::<i32>().unwrap();
        let op = op.unwrap();
        match op {
            '+' => num1 + num2,
            '-' => num1 - num2,
            '*' => num1 * num2,
            '/' => num1 / num2,
            _ => unreachable!()
        }
    }
}

struct UserTyper<T: Computer> {
    computer: T,
    expr: String
}

impl<T: Computer> UserTyper<T> {
    fn new(computer: T) -> Self {
        Self {
            computer,
            expr: String::new()
        }
    }

    fn type_expr(&mut self) {
        self.expr.clear();
        print!("Please type an expression: ");
        io::stdout().flush().expect("Failed to flush stdout");
        io::stdin().read_line(&mut self.expr).expect("Failed to read line");
    }

    fn compute(&mut self) -> i32 {
        self.computer.compute(&self.expr)
    }
}
```

## 9、智能指针和内部可变性

| **智能指针类型** | **描述**                                               | **适用场景**                                                |
| ---------------- | ------------------------------------------------------ | ----------------------------------------------------------- |
| Box<T>           | 最基础的智能指针，把值存放在堆上                       | 当你需要在堆上分配数据（如大小在编译期未知 / 递归数据结构） |
| Rc<T>            | 单线程引用计数 (reference counting)                    | 多处共享所有权 (所有者数量不固定)，但在单线程里使用         |
| Arc<T>           | 线程安全 (原子引用计数)                                | 在多个线程之间共享所有权                                    |
| RefCell<T>       | 内部可变性 (interior mutability)，在运行时检查借用规则 | 你想在编译期获得不可变引用，但是内部数据还需要可变 (单线程) |
| Cell<T>          | 类似 RefCell，但更简单，用于 Copy 类型                 | 对简单类型 (如数字) 进行内部可变性操作                      |
| Weak<T>          | 和 Rc / Arc 配合使用，不会增加引用计数                 | 用于解决循环引用 (比如循环数据结构)                         |

```rust

// Box<T>
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    let list = Cons(1,
        Box::new(Cons(2,
            Box::new(Cons(3, Box::new(Nil)))
        ))
    );
    // 这样我们就可以创建一个递归的数据结构，Box 负责将递归“断开”并分配在堆上
}

//Rc<T>
use std::rc::Rc;

fn main() {
    let a = Rc::new(5);
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);

    println!("a = {}, b = {}, c = {}", a, b, c);
    println!("Reference count = {}", Rc::strong_count(&a)); // 查看引用计数
}



// Arc
use std::sync::Arc;
use std::thread;

fn main() {
    let num = Arc::new(5);
    let mut handles = vec![];

    for _ in 0..3 {
        let num_clone = Arc::clone(&num);
        let handle = thread::spawn(move || {
            println!("num in thread = {}", num_clone);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    println!("Final count = {}", Arc::strong_count(&num));
}



// RefCell<T>
use std::cell::RefCell;

fn main() {
    let data = RefCell::new(42);

    {
        let mut val = data.borrow_mut();
        *val += 10;
    }

    println!("data = {}", *data.borrow());
}



// Cell<T>
use std::cell::Cell;

fn main() {
    let c = Cell::new(5);
    c.set(c.get() + 10);
    println!("c = {}", c.get());
}



// Weak<T> Rc<T> 配合

use std::rc::{Rc, Weak};
use std::cell::RefCell;

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade()); // None
}

```

**为什么使用智能指针 (Use Cases & 优势)**

- 它使得内存管理更加灵活：不仅仅是所有权转移，还可以共享或动态借用。 
- 它帮助构造复杂的数据结构 (如图、树、链表) 时安全地管理所有权。
- 它允许在不牺牲内存安全的情况下进行 *内部可变性* (interior mutability) (像 RefCell)。
- 在并发场景中 (多线程) 可以使用 Arc 安全地共享数据。

**注意事项与陷阱**

- **循环引用**：使用 Rc 时，如果两个 Rc 互相引用，会导致内存永远不会释放。使用 Weak 可以打破这种循环。 
- **性能成本**：引用计数 (如 Rc / Arc) 带有运行时开销 (增加/减少计数)。
- **运行时借用检查**：RefCell<T> 的借用规则在运行时检查，如果你违反 (如多重可变借用)，会 panic。
- **线程安全**：Rc 不是线程安全的，跨线程应该用 Arc + Mutex / RwLock。
- **Deref 强制转换**：智能指针通过 Deref trait 提供“像引用一样”的行为，但不能滥用，实现 Deref 时要小心。 

# **二、高阶**

## **1、泛型**

- 函数：`fn largest<T>(list: &[T]) -> &T { ... }`
- 结构体：`struct Point<T> { x: T, y: T }`
- 枚举：`enum Option<T> { Some(T), None }`
- 方法：`impl<T> Point<T> { ... }`

```rust
use std::ops::Add;

fn main() {
    let result = add(1, 2);
    println!("result is {}", result);

    let result = add(1u8, 2u8);
    println!("result is {}", result);

    let result = add(1.0f32, 2.0f32);
    println!("result is {}", result);

    let result = add(1.0f64, 2.0f64);
    println!("result is {}", result);

    let point_a = Point { x: 1, y: 2 };
    let point_b = Point { x: 3, y: 4 };
    let result = add(point_a, point_b);
    println!("{:?} + {:?} = {:#?}", point_a, point_b, result);

    let h_point_a = HeavyPoint { x: 2, y: 3 };
    let h_point_b = HeavyPoint { x: 4, y: 5 };
    let result = add2(&h_point_a, &h_point_b);
    println!("{:?} + {:?} = {:#?}", h_point_a, h_point_b, result);
}

fn add<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

fn add2<T>(a: &T, b: &T) -> T
where
    for<'a> &'a T: Add<Output = T>
{
    // T = HeavyPoint
    a + b
}

#[derive(Debug, Copy, Clone)]
struct Point<T = i32> {
    x: T,
    y: T
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Point { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

#[derive(Debug)]
struct HeavyPoint<T = i32> {
    x: T,
    y: T
}

impl Add for &HeavyPoint {
    type Output = HeavyPoint;

    fn add(self, rhs: Self) -> Self::Output {
        HeavyPoint { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}
```

## **2、闭包**

- 语法：`let add_one = |x| x + 1;`
- 捕获环境：借用、可变借用、获取所有权
- 特征：`Fn`, `FnMut`, `FnOnce`

```rust
fn main() {
    let name = String::from("Venus");

    // struct MyFn {
    //     name: String
    // }
    //
    // impl MyFn {
    //     fn new(name: String) -> Self {
    //         Self { name }
    //     }
    //     fn call(self) {
    //         say_hello(self.name)
    //     }
    // }

    // let say = MyFn::new(name);
    // say.call();
    // say.call();

    // let mut count = 0;
    //
    // let inc = || count += 1;

    // struct MyFn {
    //     count: i32
    // }
    // impl MyFn {
    //     fn new(count: i32) -> Self {
    //         Self { count }
    //     }
    //     fn call(&mut self) {
    //         self.count += 1;
    //     }
    // }

    // let mut inc = MyFn::new(1);
    // inc.call();
    // inc.call();
    // inc.call();

    let say = || say_hello(name);

    delegate(say);

    (0..10).for_each(|i| println!("{}", i))
}

fn say_hello(name: String) {
    println!("Hello, {}!", name);
}

fn delegate<F: FnOnce()>(f: F) {
    f();
}
```

## **3、错误处理**

- `panic!`：不可恢复错误
- `Result<T, E>`：可恢复错误
- 处理方法：`match`, `unwrap()`, `expect()`, **`?`**运算符

```rust
use std::io;
use std::io::Error;

fn main() -> Result<(), MyError> {
    let age = 20;
    let result = do_something(age).map_err(|err| format!("{err}"))?;
    println!("result: {}", result);
    Ok(())
    // if err != nil { return nil }
}

fn do_something(age: u8) -> Result<String, i32> {
    if age > 20 {
        Ok(String::from("ok"))
    } else {
        Err(1)
    }
}

#[derive(Debug)]
struct MyError(String);

impl From<i32> for MyError {
    fn from(code: i32) -> Self {
        match code {
            1 => MyError("Biz error".to_string()),
            1000 => MyError("too young error".to_string()),
            _ => MyError("Unknown error".to_string()),
        }
    }
}

impl From<String> for MyError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

type MyResult<T> = Result<T, MyError>;

enum AppError {
    DatabaseError(String),
    JwtError(String),
    Unauthorized,
    BadRequest(i32),
    IoError(String),
}

impl From<io::Error> for AppError {
    fn from(value: Error) -> Self {
        Self::IoError(format!("io error: {}", value))
    }
}
```

## 4、模块和库

- `mod`
- `crate`

```rust
// utils.rs
use serde::{Deserialize, Serialize};
use crate::error::AppResult;

pub fn to_json<T: Serialize>(value: &T) -> AppResult<String> {
    let json = serde_json::to_string(value)?;
    println!("转换 JSON 成功: {json}");

    Ok(json)
}

pub fn from_json<'a, T: Deserialize<'a>>(json: &'a str) -> AppResult<T> {
    let value = serde_json::from_str(json)?;

    Ok(value)
}

// error.rs
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("JSON错误: {0}")]
    JsonError(#[from] serde_json::Error)
}

// main.rs
mod utils;
mod error;

use serde::{Deserialize, Serialize};
use crate::error::AppResult;
use crate::utils::to_json;

fn main() -> AppResult<()> {
    let person = Person {
        name: "Venus",
        desc: "这是一个描述",
        age: 21
    };

    let json = to_json(&person)?;
    println!("得到JSON: {}", json);

    let new_person: Person = serde_json::from_str(json.as_str())?;
    println!("得到对象: {:?}", new_person);

    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
struct Person<'a> {
    name: &'a str,
    desc: &'a str,
    age: u8
}
```

- 测试

```rust
use std::f64::consts::PI;

pub trait Shape {
    fn name(&self) -> &str;
    fn area(&self) -> f64;
}

pub struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

impl Shape for Rectangle {
    fn name(&self) -> &str {
        "Rectangle"
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }
}

pub struct Circle {
    radius: f64,
}

impl Circle {
    pub fn new(radius: f64) -> Self {
        Self { radius }
    }
}

impl Shape for Circle {
    fn name(&self) -> &str {
        "Circle"
    }

    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

pub fn calculate_all_shape_area(shapes: &[&dyn Shape]) -> f64 {
    shapes.iter().map(|shape| shape.area()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rectangle_area() {
        let rect = Rectangle::new(10.0, 20.0);
        assert_eq!(rect.area(), 200.0);
    }

    #[test]
    fn test_circle_area() {
        let circle = Circle::new(10.0);
        assert_eq!(circle.area(), PI * 100.0);
    }

    #[test]
    fn test_calculate_all_shape_area() {
        let rect = Rectangle::new(10.0, 20.0);
        let circle = Circle::new(10.0);
        let shapes: Vec<&dyn Shape> = vec![&rect, &circle];
        assert_eq!(calculate_all_shape_area(&shapes), 200.0 + PI * 100.0);
    }
}
```

## **5、多线程**

- 创建线程：`thread::spawn(|| { ... })`
- 消息传递：`mpsc::channel()`
- 共享状态：`Mutex<T>`, `Arc<T>`
- 线程安全：`Arc<Mutex<T>>`, `RwLock<T>`

```rust
use std::{any, thread};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;

const TOTAL: u64 = 1000000000;

fn main() {
    count_time(serialized_calculate);
    count_time(parallel_calculate);
    count_time(scoped_calculate);
    count_time(channel_calculate);
}

fn count_time<F: FnOnce()>(f: F) {
    let name = any::type_name::<F>();
    let start = Instant::now();
    f();
    println!("[{name}] 总耗时: {} ms", start.elapsed().as_millis());
}

fn serialized_calculate() {
    let mut sum = 0;
    for i in 0..TOTAL {
        sum += i;
    }
    println!("sum: {}", sum);
}

fn parallel_calculate() {
    let chunk_size = TOTAL / 16;
    let sum = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for i in 0..16 {
        let start = i * chunk_size;
        let end = if i == 15 {
            TOTAL
        } else {
            (i + 1) * chunk_size
        };
        let sum_clone = Arc::clone(&sum);

        let handle = thread::spawn(move || {
            let mut local_sum = 0;
            for i in start..end {
                local_sum += i;
            }

            let mut sum = sum_clone.lock().unwrap();
            *sum += local_sum;
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("sum: {}", sum.lock().unwrap());
}

fn scoped_calculate() {
    let chunk_size = TOTAL / 16;
    let sum = Mutex::new(0);

    thread::scope(|scope| {
        for i in 0..16 {
            let start = i * chunk_size;
            let end = if i == 15 {
                TOTAL
            } else {
                (i + 1) * chunk_size
            };
            let sum_ref = &sum;

            scope.spawn(move || {
                let mut local_sum = 0;
                for i in start..end {
                    local_sum += i;
                }

                let mut sum = sum_ref.lock().unwrap();
                *sum += local_sum;
            });
        }
    });

    println!("sum: {}", sum.lock().unwrap());
}

fn channel_calculate() {
    let chunk_size = TOTAL / 16;
    let (tx, rx) = mpsc::channel();

    for i in 0..16 {
        let start = i * chunk_size;
        let end = if i == 15 {
            TOTAL
        } else {
            (i + 1) * chunk_size
        };
        let tx = tx.clone();

        thread::spawn(move || {
            let mut local_sum = 0;
            for i in start..end {
                local_sum += i;
            }

            tx.send(local_sum).unwrap();
        });
    }

    drop(tx);

    let mut sum = 0;
    while let Ok(local_sum) = rx.recv() {
        sum += local_sum;
    }

    println!("sum: {}", sum);
}
```

## **6、异步编程**

- `async`/`await`：异步函数和等待点
- `Future` 特征：表示异步计算
- 异步运行时：`tokio`, `async-std`
- 异步函数：`async fn read_file() -> Result<String> { ... }`
- 等待 Future：`let content = read_file().await?;`
- 并发执行：`join!`, `select!`
- 异步流：`Stream` 特征，类似于同步的 `Iterator`
- 异步互斥锁：`tokio::sync::Mutex`

```rust
#[tokio::main]
async fn main() {
    //  Future Promise pending resolved rejected
    let result = tokio::fs::read_to_string("demo.txt").await;
    match result {
        Ok(content) => println!("File content: {}", content),
        Err(error) => println!("Error reading file: {}", error),
    }

    // Promise.all()
    // tokio::join!(
    //     say_hello(),
    //     say_goodbye()
    // );

    tokio::select! {
        result = say_hello() => {
            println!("{result}");
        },
        _ = tokio::time::sleep(tokio::time::Duration::from_millis(1500)) => {
            println!("超时了");
        }
    }
}

async fn say_hello() -> &'static str {
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    "Hello Venus"
}

async fn say_goodbye() {
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    println!("Goodbye, Venus");
}
```

## 7、宏

- 声明宏：`macro_rules!`
- 过程宏：
  - 派生宏：`#[derive(Debug)]`
  - 属性宏：`#[get("/users")]`
  - 函数宏：`sql!(SELECT * FROM posts)`

```rust
macro_rules! say_hello {
    () => {
        println!("Hello, Venus");
    };
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
}

macro_rules! nameof {
    ($name:ident) => {
        stringify!($name)
    };
}

struct Person;

macro_rules! create_fn {
    ($name:ident, $body:expr) => {
        fn $name() -> i32 {
            $body
        }
    };
}

macro_rules! create_struct {
    ($name:ident, $($field_name:ident: $field_type:ty),*) => {
        #[derive(Debug)]
        struct $name {
            $($field_name: $field_type),*
        }

        impl $name {
            fn new($($field_name: $field_type),*) -> Self {
                Self {
                    $($field_name),*
                }
            }
        }
    };
}

macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {
        {
            use std::collections::HashMap;
            let mut map = HashMap::new();
            $(map.insert($key, $value);)*

            map
        }
    };
}

fn main() {
    say_hello!();
    say_hello!("Rust");
    println!("struct name is {}", nameof!(Person));

    create_fn!(get_one, 1);
    create_fn!(get_ten, 10);

    println!("get_one: {}", get_one());
    println!("get_ten: {}", get_ten());

    create_struct!(Student, name: String, age: u8);

    let student = Student::new(String::from("Venus"), 18);
    println!("student: {:#?}", student);

    let map = hashmap!(
        "name" => "Venus",
        "age" => "18",
        "gender" => "female"
    );
    println!("map: {:#?}", map);
}
```

## 8、不安全的 Rust

- 不安全代码块：`unsafe { ... }`
- 裸指针：`*const T`、`*mut T`

```rust
use std::collections::HashMap;
use std::marker::PhantomPinned;
use std::mem::MaybeUninit;
use std::pin::Pin;
use std::{mem, ptr};
use std::rc::Rc;
use ouroboros::self_referencing;

fn main() {
    let map = HashMap::from([
        (String::from("male"), String::from("Handsome boy")),
        (String::from("female"), String::from("Pretty girl")),
    ]);

    let my_ref_self_engine = MySelfRefEngine::new(map.clone());
    println!("Translate result: {}", my_ref_self_engine.translate("male"));

    let my_ref_self_engine2 = MySelfRefEngine2::new(map.clone());
    println!("Translate result: {}", my_ref_self_engine2.translate("male"));

    let ob_self_ref_engine = ObSelfRefEngine::create(map.clone());
    println!("Translate result: {}", ob_self_ref_engine.translate("female"));

    let rc_engine = RcEngine::new(map.clone());
    println!("Translate result: {}", rc_engine.translate("female"));

    let ref_engine = RefEngine::new(&map);
    println!("Translate result: {}", ref_engine.translate("female"));
}

const DEFAULT_VALUE: &str = "";

struct MySelfRefEngine {
    map: HashMap<String, String>,
    translator: PtrTranslator,
    _marker: PhantomPinned
}

impl MySelfRefEngine {
    fn new(map: HashMap<String, String>) -> Pin<Box<Self>> {
        let mut engine = Box::pin(Self {
            map,
            translator: PtrTranslator {
                map: ptr::null()
            },
            _marker: PhantomPinned
        });

        let map_ptr: *const HashMap<String, String> = &engine.map;
        unsafe {
            let reference = engine.as_mut().get_unchecked_mut();
            reference.translator.map = map_ptr;
        }

        engine
    }

    fn translate(&self, text: &str) -> &str {
        println!("Translation map size: {}", self.map.len());
        println!("Translating: {}", text);
        self.translator.translate(text).unwrap_or(DEFAULT_VALUE)
    }
}

struct PtrTranslator {
    map: *const HashMap<String, String>,
}

impl PtrTranslator {
    fn translate(&self, text: &str) -> Option<&str> {
        unsafe { &*self.map }.get(text).map(|s| s.as_str())
    }
}

struct RefTranslator<'a> {
    map: &'a HashMap<String, String>,
}

impl<'a> RefTranslator<'a> {
    fn translate(&self, text: &str) -> Option<&str> {
        self.map.get(text).map(|s| s.as_str())
    }
}

struct RcTranslator {
    map: Rc<HashMap<String, String>>
}

impl RcTranslator {
    fn translate(&self, text: &str) -> Option<&str> {
        self.map.get(text).map(|s| s.as_str())
    }
}

struct MySelfRefEngine2 {
    map: HashMap<String, String>,
    translator: RefTranslator<'static>,
    _marker: PhantomPinned
}

impl MySelfRefEngine2 {
    fn new(map: HashMap<String, String>) -> Pin<Box<Self>> {
        let mut engine = Box::pin(Self {
            map,
            translator: RefTranslator {
                map: unsafe { MaybeUninit::uninit().assume_init() }
            },
            _marker: PhantomPinned
        });

        // let map_ptr: *const HashMap<String, String> = &engine.map;
        // unsafe {
        //     let reference = engine.as_mut().get_unchecked_mut();
        //     reference.translator.map = &*map_ptr;
        // }
        let map_ptr= unsafe {
            mem::transmute(&engine.map)
        };
        unsafe {
            let reference = engine.as_mut().get_unchecked_mut();
            reference.translator.map = map_ptr;
        }
        engine
    }

    fn translate(&self, text: &str) -> &str {
        println!("Translation map size: {}", self.map.len());
        println!("Translating: {}", text);
        self.translator.translate(text).unwrap_or(DEFAULT_VALUE)
    }
}

/// func fn(A)
/// B extends A
/// fn(B)
/// func fn2(arg func(A))
/// A extends Z
/// fn2(func(Z))

#[self_referencing]
struct ObSelfRefEngine {
    map: HashMap<String, String>,
    #[borrows(map)]
    #[covariant]
    translator: RefTranslator<'this>,
}

impl ObSelfRefEngine {
    fn create(map: HashMap<String, String>) -> Self {
        ObSelfRefEngineBuilder {
            map,
            translator_builder: |map| {
                RefTranslator {
                    map,
                }
            }
        }.build()
    }

    fn translate(&self, text: &str) -> &str {
        println!("Translation map size: {}", self.borrow_map().len());
        println!("Translating: {}", text);
        self.borrow_translator().translate(text).unwrap_or(DEFAULT_VALUE)
    }
}

struct RcEngine {
    map: Rc<HashMap<String, String>>,
    translator: RcTranslator,
}

impl RcEngine {
    fn new(map: HashMap<String, String>) -> RcEngine {
        let map = Rc::new(map);
        RcEngine {
            map: Rc::clone(&map),
            translator: RcTranslator {
                map
            }
        }
    }

    fn translate(&self, text: &str) -> &str {
        println!("Translation map size: {}", self.map.len());
        println!("Translating: {}", text);
        self.translator.translate(text).unwrap_or(DEFAULT_VALUE)
    }
}

struct RefEngine<'a> {
    map: &'a HashMap<String, String>,
    translator: RefTranslator<'a>,
}

impl<'a> RefEngine<'a> {
    fn new(map: &'a HashMap<String, String>) -> RefEngine<'a> {
        RefEngine {
            map,
            translator: RefTranslator {
                map
            }
        }
    }

    fn translate(&self, text: &str) -> &str {
        println!("Translation map size: {}", self.map.len());
        println!("Translating: {}", text);
        self.translator.translate(text).unwrap_or(DEFAULT_VALUE)
    }
}
```

## 9、练习2：复杂计算器

- 计算表达式分词
- 构造 AST（抽象语法树）
- 根据 AST 评估计算结果

## 10、练习3：手撸JSON解析器

JSON 解析，通过 nom 库加速我们的分词过程；其中用到的 nom 分词解析器有：
1、multispace0 解析 0 或多个空格
2、tag 解析一个固定的字符串（如关键字）
3、delimited 解析通过前后（解析器）包围的内容（解析器），这是一个组合其他解析器的高阶解析器
4、alt 这是一个可选匹配解析器，组合一堆解析器，挨个解析，只要有一个解析成功就成功
5、recognize_float 识别一个浮点数解析器
6、char 一个固定的字符解析器
7、many0 零到多次重复解析的高阶解析器，解析结果为一个 Vec<O>
8、separated_list0 匹配零到多次由分隔符（解析器）分割的内容（解析器），这是一个高阶解析器
9、separated_pair 匹配一对由分隔符（解析器）分割的内容（解析器），这也是一个高阶解析器
10、opt 这是一个可选解析的高阶解析器，表示被组合的解析器能否解析到内容是可选的

```rust
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char as char_parser, multispace0, none_of},
    combinator::{map, opt, value},
    multi::{many0, separated_list0},
    number::complete::recognize_float,
    sequence::{delimited, separated_pair},
};
use serde_json::Value;

fn main() {
    let input = r#"
    {
        "name": "John",
        "age": 30,
        "city": "New York",
        "is_active": true,
        "balance": 1000.50,
        "orders": [
            {
                "id": 1,
                "amount": 100,
                "status": "completed"
            },
            {
                "id": 2,
                "amount": 200,
                "status": "pending"
            }
        ],
        "created_at": "2021-01-01T00:00:00Z"
    }
    "#;

    let result = parse_primary(input);
    assert!(result.is_ok());
    let (_, value) = result.unwrap();
    println!("Parsed JSON: {:#?}", value);
}

fn parse_null(input: &str) -> IResult<&str, Value> {
    value(
        Value::Null,
        delimited(multispace0, tag("null"), multispace0),
    )
    .parse(input)
}

fn parse_bool(input: &str) -> IResult<&str, Value> {
    delimited(
        multispace0,
        alt((
            value(Value::Bool(true), tag("true")),
            value(Value::Bool(false), tag("false")),
        )),
        multispace0,
    )
    .parse(input)
}

fn parse_number(input: &str) -> IResult<&str, Value> {
    let (input, number) = delimited(multispace0, recognize_float, multispace0).parse(input)?;

    Ok((input, Value::Number(number.parse().unwrap())))
}

fn parse_string(input: &str) -> IResult<&str, Value> {
    map(
        delimited(multispace0, recognize_string, multispace0),
        |string| Value::String(string),
    )
    .parse(input)
}

fn recognize_string(input: &str) -> IResult<&str, String> {
    map(
        delimited(char_parser('"'), many0(none_of("\"")), char_parser('"')),
        |chars| chars.into_iter().collect(),
    )
    .parse(input)
}

fn parse_array(input: &str) -> IResult<&str, Value> {
    delimited(
        multispace0,
        delimited(
            (char_parser('['), opt(multispace0)),
            map(
                separated_list0(
                    delimited(multispace0, char_parser(','), multispace0),
                    parse_primary,
                ),
                |values| Value::Array(values),
            ),
            (char_parser(']'), opt(multispace0)),
        ),
        multispace0,
    )
    .parse(input)
}

fn parse_object(input: &str) -> IResult<&str, Value> {
    delimited(
        multispace0,
        delimited(
            (char_parser('{'), opt(multispace0)),
            map(
                separated_list0(
                    delimited(multispace0, char_parser(','), multispace0),
                    separated_pair(
                        recognize_string,
                        delimited(multispace0, char_parser(':'), multispace0),
                        parse_primary,
                    ),
                ),
                |entries| Value::Object(entries.into_iter().collect()),
            ),
            (char_parser('}'), opt(multispace0)),
        ),
        multispace0,
    )
    .parse(input)
}

fn parse_primary(input: &str) -> IResult<&str, Value> {
    alt((
        parse_null,
        parse_bool,
        parse_number,
        parse_string,
        parse_array,
        parse_object,
    ))
    .parse(input)
}
```

## 11、总

### **Rust 安装与工具链（rustup, Cargo）**

安装 Rust 推荐使用官方提供的 **rustup** 工具，它既是 Rust 的安装器也是版本管理器 。例如，在 macOS/Linux 上可执行：

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

安装后，它会为你配置稳定版的 Rust 和工具链。安装完 rustup 后，**Cargo**（Rust 的包管理器和构建工具）也会一并安装 。常用的 Cargo 命令有：

- cargo new <project>：创建新项目（生成包含 Cargo.toml 和 src/main.rs 的目录） 。
- cargo build：编译项目。
- cargo run：编译并运行项目。
- cargo test：运行测试。
- cargo publish：将库发布到 [crates.io](https://crates.io/) 。

请确保经常运行 rustup update 更新 Rust（Rust 更新频繁） 。Cargo 也提供了丰富的命令帮助，如 cargo build --release 可生成针对性能优化的可执行文件 。安装完成后，可执行 cargo --version 检查版本。

### **基本语法与数据类型（变量、函数、控制流、模式匹配）**

Rust 语法与常见语言类似，但有细节差异：

- **变量声明**：使用 let 声明变量，默认不可变。例如 let x = 5;；若需可变则写 let mut y = 5;。Rust 有静态类型系统，可以显式注明类型如 let x: i32 = 5;，编译器也能通过上下文推断。const 用于声明常量。
- **基本类型**：标量类型包括整数（i32, u64 等）、浮点（f64）、bool、char（Unicode 字符），以及单位类型 () 等。复合类型有元组（(i32, f64)）和数组（固定长度，例如 [i32; 5]），常用集合型类型详见后文。
- **函数**：使用 fn 定义函数，例如 fn add(a: i32, b: i32) -> i32 { a + b }；箭头 -> 指明返回类型。函数参数和返回值都需声明类型，最后一个表达式的值即返回结果。
- **控制流**：Rust 常用的控制结构有 if/else、loop、while 和 for 循环。比如：
  - if condition { ... } else { ... } 表达式根据布尔条件执行分支。if 是表达式，可以有值；if 条件必须是 bool（无需像 C/C++ 那样将整型视为布尔）。
  - loop { ... } 无限循环，可用 break 退出，或 break expr 返回值。
  - while cond { ... } 条件循环。
  - for val in iterable { ... } 迭代循环。

    Rust 对比其他语言没有隐藏的条件分支：所有条件都显式写出。根据《Rust 程序设计语言》，“控制执行流最常见的结构是 if 表达式和循环” 。
- **模式匹配**：Rust 的 match 表达式非常强大，它可以把一个值与多个 **模式**（如字面量、变量绑定、通配符 _、甚至解构的枚举、元组等）比较，并执行对应分支的代码 。例如：

```
let number = 3;
match number {
    1 => println!("One!"),
    2 | 3 => println!("Two or three!"),
    _ => println!("Other"),
}
```

每个分支后的花括号中的代码就相当于 switch 或 case 语句块，但更灵活多样。Rust 还支持 if let 用法来简化只关心单一分支的匹配。

### **所有权、借用与生命周期（与 GC 模型对比）**

Rust 独特的 **所有权（ownership）** 系统通过编译时检查保证内存安全，无需垃圾回收 。其基本规则是：

- 每个值都有一个所有者（变量）。
- 同一时间，一个值只能有一个所有者。
- 当所有者离开作用域时，值会自动被丢弃（释放内存） 。

例如：将变量 x 赋值给 y 时，所有权会移动（move）到 y，之后 x 不再可用。这杜绝了空指针和双重释放问题。**借用（borrowing）** 通过引用实现共享访问：前面加 & 表示借用，&mut 表示可变借用。借用遵循一条重要规则：同时只能有一个可变引用，或任意多个不可变引用（互斥访问）。编译期检查保证借用引用的生命周期有效，不会产生悬空引用 。借用是一种“暂时借用，不拥有所有权”的概念，就像日常借东西，使用后要归还 。

Rust 不依赖 GC，而是采用类似 C++ 的 RAII（资源获取即初始化）模式：当变量离开作用域时自动调用 drop 函数释放资源 。这种设计让 Rust 可以在编译时检查内存和线程安全（通过 Send/Sync 标记），而运行时几乎无需额外开销 。与其他语言的 GC 模型相比，Rust 静态策略可以提供更确定的性能和无停顿的体验，同时仍然保证安全。

### **模块系统与项目结构**

Rust 的模块系统由 **包（Package）**、**包（Crate）**、**模块（Module）** 以及路径（Path）组成 。

- **包（Package）**：一个 Cargo 包含一个或多个 Crate，并有一个 Cargo.toml。发布到 [crates.io](http://crates.io) 的通常是包（package）。
- **Crate**：Rust 的库或可执行项目单元。一个 Crate 可以是二进制（有 [main.rs](http://main.rs)）或库（[lib.rs](http://lib.rs)），编译时从入口文件（crate root）展开模块树 。Cargo 新建项目时会自动生成一个包，默认包含一个二进制 crate，入口在 src/main.rs 。例如：

```
cargo new my-project
ls my-project
# 包含: Cargo.toml, src/main.rs
``` [oai_citation:18‡kaisery.github.io](https://kaisery.github.io/trpl-zh-cn/Rust%20%E7%A8%8B%E5%BA%8F%E8%AE%BE%E8%AE%A1%E8%AF%AD%E8%A8%80%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%E7%89%88.pdf#:~:text=%E8%AE%A9%E6%88%91%E4%BB%AC%E6%9D%A5%E7%9C%8B%E7%9C%8B%E5%88%9B%E5%BB%BA%E5%8C%85%E7%9A%84%E6%97%B6%E5%80%99%E4%BC%9A%E5%8F%91%E7%94%9F%E4%BB%80%E4%B9%88%E3%80%82%E9%A6%96%E5%85%88%EF%BC%8C%E6%88%91%E4%BB%AC%E8%BE%93%E5%85%A5%E5%91%BD%E4%BB%A4%20cargo%20new%20my,project%2Fsrc%20main.rs)。  
```

- 
- **模块和** **use**：Crate 内可以用 mod 声明子模块，Rust 会在对应文件或目录中查找代码。例如，在 src/main.rs写 mod garden;，编译器会寻找 src/garden.rs 或 src/garden/mod.rs 。模块内的成员默认私有；使用 pub mod或 pub 标记可以公开模块或其中的项。use 关键字用于引入路径缩短访问（例如 use crate::garden::vegetables::Asparagus; 从冗长路径提取标识符） 。
- **项目结构**：由 Cargo 管理的项目目录通常包含 Cargo.toml（项目元数据）和 src 目录（源码）。通过规范，Cargo 知道 src/main.rs 或 src/lib.rs 是 crate 根文件 。子模块文件放在与 mod 声明对应的路径下，如 src/foo.rs 或 src/foo/mod.rs。

总之，Rust 项目通过 Cargo 组织，一个 Cargo 包可包含一个库 crate 和任意多个二进制 crate，模块通过文件和目录层次管理代码作用域 。

### **错误处理机制（Result、panic、?运算符）**

Rust 区分**可恢复错误**和**不可恢复错误**：

- panic! 宏：用于遇到不可恢复错误时立即终止程序（抛出恐慌）。例如数组越界、调用 unwrap() 导致的错误等。
- Result<T, E>：用于返回可能失败的操作（可恢复错误）。如果函数可能失败，应返回 Result<T, E>，调用者通过匹配 Ok(v) 或 Err(e) 来处理成功或错误 。Result 强制调用者显式处理错误路径，避免忽略失败。
- ? 运算符：用于快速将 Err 向上传播。如果表达式返回 Err(e)，? 会使当前函数返回 Err(e)；否则返回 Ok(v)中的值。这极大简化了处理链式错误的代码 。例如：

```
fn read_username(path: &str) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;          // 若失败则直接返回 Err
    let mut s = String::new();
    file.read_to_string(&mut s)?;                        // 若失败则直接返回 Err
    Ok(s)
}
```

正确使用 panic! 和 Result 以及 ? 运算符可以使错误处理更清晰、安全 。

### **泛型与 trait（特征）**

Rust 支持**泛型（generics）**，允许在定义函数、结构体、枚举等时引入类型参数，从而对多种具体类型复用代码。例如：fn largest<T: PartialOrd>(list: &[T]) -> &T 可以接受任何实现了 PartialOrd 的类型列表。标准库里常见的 Option<T>, Vec<T>, HashMap<K,V>, Result<T,E> 等都是泛型类型 。通过泛型，你可以编写与类型无关的通用代码，并通过约束（trait bounds）限制泛型类型的行为。

**Trait（特征）** 类似于其他语言中的接口，定义了一组方法和关联项。类型可以实现 trait，从而拥有该 trait 的行为。例如，Rng trait 定义了随机数生成器所需的方法，要使用这些方法，需在作用域中引入该 trait（如 use rand::Rng;），然后就可以调用 gen_range 等方法 。Trait 可以用作泛型约束，如 fn print<T: Display>(x: T) 要求 T实现了 Display trait。Rust 还支持“派生（derive）”机制，对常见 trait（Debug, Clone 等）自动生成默认实现。

总之，泛型使代码高度复用，trait 则定义行为契约，两者结合使用可以写出灵活而安全的抽象代码 。

### **常用标准库功能（集合、字符串、文件 IO、Option）**

Rust 的标准库提供了丰富的常用类型和工具：

- **集合类型**：常用的数据结构有动态数组 Vec<T>、字符串 String（堆上可变字符串）、HashMap<K,V>、HashSet<T> 等 。例如 let mut v = Vec::new(); v.push(1); 创建并操作动态数组。
- **字符串与切片**：String 是拥有所有权的可变 UTF-8 字符串类型，存储在堆上；&str 是不可变的字符串切片类型，通常用于字面量和借用字符串 。字符串支持丰富的方法，如连接、分割、格式化（使用 format!宏）。
- **Option**：枚举类型，用于表示可能存在或不存在的值。定义为 enum Option<T> { None, Some(T) } 。不同于其他语言的空值，Option<T> 明确表示“可能为空”的情况，强制编译时处理 Some 和 None，避免了空指针错误 。例如：if let Some(x) = maybe_value { /* 有值 */ } else { /* None */ }。
- **文件和 IO**：标准库通过 std::fs 和 std::io 提供文件操作接口。如 std::fs::File::open("hello.txt") 返回 Result<File, std::io::Error> 。成功时可得到文件句柄（File），失败时返回错误信息。这些 IO 操作通常返回 Result，需妥善处理。还有read_to_string、write!宏、BufReader/Writer 等多种接口简化文件读写。

总之，Rust 标准库覆盖常见需求：例如 Vec<T>, HashMap<K,V>, String 等集合与字符串类型，Option<T> 和 Result<T,E> 等枚举用于错误和空值，std::fs/std::io 提供文件输入输出等 。

### **并发与异步（线程、通道、async/await）**

Rust 提供安全的并发编程模型。**线程**方面，标准库的 std::thread 模块使用一对一线程模型：每个 Rust 线程对应一个系统线程。创建线程使用 thread::spawn，传入一个闭包。例如：

```
thread::spawn(|| {
    println!("Hello from a new thread!");
});
```

这会并发执行新线程中的代码 。线程句柄可以用 join() 等待线程结束。注意 Rust 要求在多线程环境下所有权转移到新线程，常在闭包前加 move 来强制转移所有权。

**消息传递（通道）**：Rust 的 std::sync::mpsc 模块提供多生产者-单消费者信道。调用 mpsc::channel() 返回 (tx, rx)，其中 tx.send(value) 将值发送到通道，接收端 rx.recv() 阻塞等待返回值 。发送操作返回 Result<T, E>，如果接收端已被丢弃，发送会失败返回错误 ；示例中使用 unwrap() 会在此时 panic。信道机制无需锁即可在线程间安全交换数据，是常见的并发模式。

**异步/await**：Rust 的异步模型基于 Future trait 和 async/await 语法。异步块或函数被编译为返回实现了 Future trait 的类型。比如 async fn foo() -> i32 实际返回一个 future 值，并不会在函数调用时立即执行，必须在 **异步运行时**（如[Tokio](https://tokio.rs/)）驱动下 .await 才执行。Rust 官方并不内置 runtime，需要使用第三方库（如 Tokio）提供异步 I/O 和调度 。Tokio 是最流行的 Rust 异步运行时之一，广泛用于高性能网络应用 。总之，Rust 支持传统线程并发和基于 async/await 的轻量级异步并发，两者可以组合使用 。

### **宏与元编程**

Rust 的宏允许在编译时生成代码，是元编程的主要手段。Rust 有两类宏：**声明式宏**（macro_rules!）和**过程宏**（包括自定义 derive、属性宏、函数宏等）。使用宏时通常会看到末尾带 ! 的调用，比如内置的 println!、vec!、format! 等。比如：

```
println!("Hello, {}", name);
let v = vec![1, 2, 3];
let s = format!("{} {}", "foo", "bar");
```

println! 和 format! 会按格式生成代码输出结果 。在看到 ! 时表示这是宏调用，不是普通函数 。宏规则允许你定义类似模板的语法，把重复代码模式抽象化。过程宏（如 #[derive(Debug)]）则通过标注自动为类型生成代码实现。总之，Rust 宏功能强大，允许你写出简洁的 DSL 或重复代码生成，从而减少样板代码。

### **测试、构建、发布（Cargo 用法）**

Rust 内置了测试框架。只需在代码中编写带 #[test] 属性的函数，测试函数体内可以使用断言（如 assert_eq!）验证行为。运行项目时使用 cargo test，Cargo 会编译成测试二进制并并发运行所有测试（默认并行执行） 。通过并行运行测试可以快速反馈。测试的输出会被捕获，默认只显示测试结果。失败测试会打印详细错误原因。可以使用 cargo test -- --show-output 查看所有打印内容。

在构建方面：cargo build 编译程序（默认的 dev 配置）；cargo run 编译并执行；若需要发布版，请执行 cargo build --release，它会优化代码并将可执行文件置于 target/release/ 。发布库时需在 Cargo.toml 中填写元数据（如 name、version、authors、license、description 等），然后使用 cargo publish 将包上传到 [crates.io](https://crates.io/) 。执行 cargo publish 之前可先用 cargo publish --dry-run 或 cargo package 检查打包结果 。发布后，其他用户就可以通过 [crates.io](http://crates.io) 安装你的库了。

### **与 C 语言互操作（FFI 简介）**

Rust 支持与 C 语言的互操作（FFI）。**调用 C 代码**：使用 extern "C" 块声明外部 C 函数。例如：

```
extern "C" {
    fn abs(input: i32) -> i32;
}
```

因为 C 代码不遵循 Rust 的安全约束，这些外部函数调用默认被认为是不安全的，需要在 unsafe 块中使用 。例如上例调用 abs(-3) 时应置于 unsafe { abs(-3) } 中。

**让 C 调用 Rust**：若要让 C 语言调用 Rust 函数，需要使用 extern "C" fn 并且加上 #[no_mangle] 属性以禁用 Rust 的名称重整。例如：

```
#[no_mangle]
pub extern "C" fn call_from_c() {
    println!("Called from C!");
}
```

这样生成的函数名为 call_from_c ，可被 C 代码链接调用 。需要注意导出到 C 的函数必须保证正确使用 extern "C" 调用约定，且使用 unsafe 交互时需自行确保安全性 。

对于复杂的 C 头文件，可以使用 [bindgen](https://github.com/rust-lang/rust-bindgen) 等工具自动生成 Rust 绑定。总之，Rust 的 FFI 主要通过 extern "C" 和 #[no_mangle] 实现双向桥接，与 C 代码共享数据时要特别注意内存布局和所有权规则。

### **常见社区库（如 Tokio、Serde、Clap 等**

- **Tokio**：广泛使用的异步运行时和生态集合，提供高性能的异步网络 IO、任务调度等。使用 async/await 编写异步代码时通常会选择 Tokio 或类似运行时 。
- **Serde**：Rust 的序列化/反序列化框架，提供将数据结构与 JSON、YAML、Toml 等格式互相转换的功能。通过为类型派生 Serialize 和 Deserialize trait，用户可以方便地读写各种格式的数据 。
- **Clap**：命令行参数解析库，支持声明式宏和构建器方式定义命令行界面，自动生成帮助文档，极简化命令行工具开发。
- 其他常见库：rand（随机数），reqwest（HTTP 客户端，基于 Tokio 异步），regex（正则表达式），rayon（数据并行），log/env_logger（日志）等等。这些库在 [crates.io](http://crates.io) 都很活跃，满足不同领域需求。

