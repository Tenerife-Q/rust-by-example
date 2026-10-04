// ch08_flow_control/src/bin/16_if_let.rs
//! 8.6 if let 精读

enum Foo {
    Bar,
    Baz,
    Qux(u32),
}

fn main() {
    let number = Some(7);
    let letter: Option<i32> = None;
    let emoticon: Option<i32> = None;

    // 1. 替代繁琐的 match number { Some(i) => ..., _ => () }
    if let Some(i) = number {
        println!("Matched {:?}!", i);
    }

    // 2. if let 搭配 else
    if let Some(i) = letter {
        println!("Matched {:?}!", i);
    } else {
        println!("Didn't match a number. Let's go with a letter!");
    }

    // 3. if let 搭配 else if / else if let
    let i_like_letters = false;

    if let Some(i) = emoticon {
        println!("Matched {:?}!", i);
    } else if i_like_letters {
        println!("Didn't match a number. Let's go with a letter!");
    } else {
        println!("I don't like letters. Let's go with an emoticon! :)");
    }

    // 4. 解构非 Option 的 Enum 变体
    let a = Foo::Bar;
    let b = Foo::Qux(100);

    if let Foo::Bar = a {
        println!("a is foo::bar");
    }

    if let Foo::Qux(value) = b {
        println!("b is foo::qux with value {}", value);
    }
}