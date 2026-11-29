# anyrust

![](https://img.shields.io/badge/language-Rust-red) ![](https://img.shields.io/badge/version-0.4.1-brightgreen) [![GitHub license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/myyrakle/anyrust/blob/master/LICENSE)

A library that provides a type system as flexible and powerful as Javascript.

## Usage 

Usage is simple and intuitive.
All you have to do is box the value into the anyrust::Any type and use it appropriately.

Below is a simple example.
```rust
use anyrust::*;

fn main() {
    let a = any(5);
    let b = any("10");
    let result = a + b;

    println!("result: {result}"); // result: 510
}
```

## Primitives

The basic integer type, basic float type, boolean type, and string type support mutual conversion with Any without any problem.

## Array

Arrays are supported through the `anyrust::Array` type. This is compatible with `Vec<Any>`.
```rust
    let mut arr = array![1, 2, 3, 4, 5];
    arr.push(4444);
    arr.push("foo");

    for e in arr {
        println!("{e}");
    }
```

## Map

KV Map is supported through the `anyrust::Map` type. This is compatible with `HashMap<Any,Any>`.
```rust
    let mut map = map!{
        "name" => "John Doe", 
        "age" => 30,
    };
    map.set("is_adult", true);

    println!("{}", map.to_string());

    for (k, v) in map.to_map() {
        println!("{}: {}", k, v);
    }
```

## Object

Javascript-like objects are supported through the `anyrust::Object` type. You can easily create it with the `object!` macro.
Like Javascript, objects are shared by reference (`clone()` refers to the same object), property keys are strings, and insertion order is preserved.
```rust
    let mut person = object!{
        name: "John Doe",
        age: 30,
    };
    person["job"] = any("developer");
    person["greet"] = function!(name => { any("hello, ") + name });

    let mut alias = person.clone();
    alias["age"] = any(31);
    println!("{}", person["age"]); // 31

    let copied = person.deep_clone(); // independent copy

    println!("{}", person.keys()); // [name, age, job, greet]
    println!("{}", person["greet"].call(params!["Tom"])); // hello, Tom
```

Properties that are not found are looked up along the prototype chain.
```rust
    let proto = object!{ kind: "human" };
    let person = object!{ name: "John" };
    person.set_prototype_of(proto);

    println!("{}", person["kind"]); // human
```

Methods can be created with the `method!` macro. The first identifier is bound to `this`, which is the object the method is invoked on.
```rust
    let mut counter = object!{ count: 0 };
    counter["inc"] = method!(this, n => {
        this["count"] += n;
        this["count"].clone()
    });

    counter.invoke("inc", params![1]);
    counter.invoke("inc", params![2]);
    println!("{}", counter["count"]); // 3

    let inc = counter["inc"].bind(counter.clone()); // fixed `this`
    inc.call(params![1]);
    let other = object!{ count: 100 };
    counter["inc"].call_with_this(other, params![1]); // explicit `this`
```

## Function 

Function types are provided through the `Function` type. You can easily create it with the `function!` macro.
```rust
    let add = function!(lhs, rhs => {
        lhs + rhs
    });

    let result = add.call(array![1, 2]);
    println!("Result: {}", result);

    let four: Any = function!( => {
        let sum = any(4444);
        sum
    });

    let result = four.call(array![]);
    println!("Result: {}", result);
```

You can also use function composition through the >> operator.
```rust
    let add = function!(lhs, rhs => {
        println!("lhs: {}, rhs: {}", lhs, rhs);
        lhs + rhs
    });

    let negative = function!(num => {
        num * any(-1)
    });

    let composite = add >> negative;

    let result = composite.call(params![1, 2]);

    println!("Result: {}", result); // -3
```