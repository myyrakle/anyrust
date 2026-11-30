#![allow(non_upper_case_globals)]
#![allow(clippy::vec_init_then_push)]
#![allow(clippy::if_same_then_else)]

use std::{
    any::TypeId,
    cell::{RefCell, UnsafeCell},
    collections::HashMap,
    fmt::{Debug, Display},
    hash::Hash,
    ops::{
        Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Div,
        DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Not, Shl, ShlAssign, Shr, ShrAssign, Sub,
        SubAssign,
    },
    rc::Rc,
    sync::LazyLock,
};

use dyn_clone::{clone_trait_object, DynClone};

/// shortcut function for creating any value
pub fn any(value: impl Into<Any>) -> Any {
    value.into()
}

/// any trait
pub trait Anyable:
    std::any::Any + Send + Sync + std::fmt::Debug + DynClone + Display + AutoCast + DynClone
{
}

clone_trait_object!(Anyable);

impl<
        T: std::any::Any + Send + Sync + std::fmt::Debug + DynClone + Display + AutoCast + DynClone,
    > Anyable for T
{
}

/// type of null value
#[derive(Debug, Clone, Copy)]
pub struct Null;

/// null value
#[allow(non_upper_case_globals)]
pub(crate) const _null: Null = Null {};

/// function type
pub struct Function {
    f: Rc<dyn Fn(Any, Any) -> Any>,
    args_count: usize,
}

impl Debug for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<function>")
    }
}

unsafe impl Send for Function {}

unsafe impl Sync for Function {}

impl Clone for Function {
    fn clone(&self) -> Self {
        Self {
            f: self.f.clone(),
            args_count: self.args_count,
        }
    }
}

impl Function {
    /// Creates a new function that receives the arguments as an array.
    pub fn new(f: impl Fn(Any) -> Any + 'static + Send + Sync, args_count: usize) -> Self {
        Self {
            f: Rc::new(move |_this, args| f(args)),
            args_count,
        }
    }

    /// Creates a new method that receives `this` and the arguments as an array.
    ///
    /// `this` is the object the method is invoked on. (See [`Any::invoke`])
    pub fn new_method(
        f: impl Fn(Any, Any) -> Any + 'static + Send + Sync,
        args_count: usize,
    ) -> Self {
        Self {
            f: Rc::new(f),
            args_count,
        }
    }

    /// Calls the function. `this` is null.
    pub fn call(&self, args: Any) -> Any {
        self.call_with_this(null.clone(), args)
    }

    /// Calls the function with the specified `this`. (`Function.prototype.call`)
    pub fn call_with_this(&self, this: Any, args: Any) -> Any {
        (self.f)(this, args)
    }

    /// Returns a new function whose `this` is fixed to the specified value. (`Function.prototype.bind`)
    pub fn bind(&self, this: impl Into<Any>) -> Self {
        let f = self.f.clone();
        let this = this.into();

        Self {
            f: Rc::new(move |_this, args| f(this.clone(), args)),
            args_count: self.args_count,
        }
    }

    /// Returns the number of declared arguments. (`Function.prototype.length`)
    pub fn args_count(&self) -> usize {
        self.args_count
    }

    pub fn composite(&self, other: Self) -> Self {
        use crate as anyrust;

        let f = self.f.clone();
        let other_f = other.f.clone();
        let args_count = self.args_count;

        Self {
            f: Rc::new(move |this, args| {
                let result = f(this.clone(), args);
                other_f(this, params![result])
            }),
            args_count,
        }
    }
}

#[cfg(test)]
mod test_function {
    use super::*;
    use crate as anyrust;

    #[test]
    fn test_function() {
        let f = Function::new(
            |args| {
                let mut sum = Any::from(0);
                for arg in args.to_array().0 {
                    sum += arg;
                }
                sum
            },
            1,
        );

        let result = f.call(array![1, 2, 3, 4, 5]);
        assert_eq!(result, Any::from(15_i64));

        let result = f.call(array![1, 2, 3, 4, 5, 7]);
        assert_eq!(result, Any::from(22_i64));
    }

    #[test]
    fn test_composite_function() {
        let add = Function::new(
            |args| {
                let lhs = args[0].clone();
                let rhs = args[1].clone();
                lhs + rhs
            },
            2,
        );

        let negative = Function::new(
            |args| {
                let value = args[0].clone();
                value * Any::from(-1)
            },
            1,
        );

        let add_result = add.call(array![1, 2]);
        assert_eq!(add_result, Any::from(3_i64), "add_result: {:?}", add_result);

        let negative_result = negative.call(array![add_result]);
        assert_eq!(
            negative_result,
            Any::from(-3_i64),
            "negative_result: {:?}",
            negative_result
        );

        let composited = add.composite(negative);

        let result = composited.call(array![1, 2]);
        assert_eq!(result, Any::from(-3_i64), "result: {:?}", result);
    }
}

#[allow(non_upper_case_globals)]
/// array type
#[derive(Debug, Clone)]
pub struct Array(Vec<Any>);

impl Default for Array {
    fn default() -> Self {
        Self::new()
    }
}

impl Array {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn push(&mut self, value: impl Into<Any>) {
        self.0.push(value.into());
    }

    pub fn pop(&mut self) -> Option<Any> {
        self.0.pop()
    }

    pub fn shift(&mut self) -> Option<Any> {
        let first_value = self.0.first().cloned()?;
        self.0.remove(0);

        Some(first_value)
    }

    pub fn unshift(&mut self, value: impl Into<Any>) {
        self.0.insert(0, value.into());
    }

    pub fn length(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn reverse(&mut self) -> &mut Self {
        self.0.reverse();
        self
    }
}

#[cfg(test)]
mod test_array {
    use super::*;

    #[test]
    fn test_push() {
        let mut a = Array::new();
        assert_eq!(a.length(), 0);

        a.push(Any::new(1));
        assert_eq!(a.length(), 1);
        assert_eq!(a.0[0], Any::from(1));
    }

    #[test]
    fn test_pop() {
        let mut a = Array::new();
        a.push(Any::new(1));
        a.push(Any::new(2));
        a.push(Any::new(3));

        assert_eq!(a.length(), 3);

        let value = a.pop().unwrap();
        assert_eq!(value, Any::from(3));
        assert_eq!(a.length(), 2);
    }

    #[test]
    fn test_shift() {
        let mut a = Array::new();
        a.push(Any::new(1));
        a.push(Any::new(2));
        a.push(Any::new(3));

        assert_eq!(a.length(), 3);

        let value = a.shift().unwrap();
        assert_eq!(value, Any::from(1));
        assert_eq!(a.length(), 2);
    }

    #[test]
    fn test_unshift() {
        let mut a = Array::new();
        assert_eq!(a.length(), 0);

        a.unshift(Any::new(1));
        assert_eq!(a.length(), 1);
        assert_eq!(a.0[0], Any::from(1));

        a.unshift(Any::new(2));
        assert_eq!(a.length(), 2);
        assert_eq!(a.0[0], Any::from(2));
    }

    #[test]
    fn test_length() {
        let mut a = Array::new();
        assert_eq!(a.length(), 0);

        a.push(Any::new(1));
        assert_eq!(a.length(), 1);

        a.push(Any::new(2));
        assert_eq!(a.length(), 2);

        a.push(Any::new(3));
        assert_eq!(a.length(), 3);
    }

    #[test]
    fn test_is_empty() {
        let mut a = Array::new();
        assert!(a.is_empty());

        a.push(Any::new(1));
        assert!(!a.is_empty());
    }

    #[test]
    fn test_reverse() {
        let mut a = Array::new();
        a.push(Any::new(1));
        a.push(Any::new(2));
        a.push(Any::new(3));

        assert_eq!(a.length(), 3);
        assert_eq!(a.0[0], Any::from(1));
        assert_eq!(a.0[1], Any::from(2));
        assert_eq!(a.0[2], Any::from(3));

        a.reverse();

        assert_eq!(a.length(), 3);
        assert_eq!(a.0[0], Any::from(3));
        assert_eq!(a.0[1], Any::from(2));
        assert_eq!(a.0[2], Any::from(1));
    }
}

/// Any Tuple type
#[derive(Debug, Clone)]
pub struct Pair((Any, Any));

impl Pair {
    pub fn new(key: impl Into<Any>, value: impl Into<Any>) -> Self {
        Self((key.into(), value.into()))
    }

    pub fn to_tuple(&self) -> (Any, Any) {
        self.0.to_owned()
    }
}

/// key-value map type
#[derive(Debug, Clone)]
pub struct Map(std::collections::HashMap<Any, Any>);

impl Default for Map {
    fn default() -> Self {
        Self::new()
    }
}

impl Map {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn set(&mut self, key: impl Into<Any>, value: impl Into<Any>) {
        self.0.insert(key.into(), value.into());
    }

    pub fn delete(&mut self, key: &Any) -> Option<Any> {
        self.0.remove(key)
    }

    pub fn get(&self, key: &Any) -> Option<&Any> {
        self.0.get(key)
    }

    pub fn get_mut(&mut self, key: &Any) -> Option<&mut Any> {
        self.0.get_mut(key)
    }

    pub fn length(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod test_map {
    use super::*;

    #[test]
    fn test_set() {
        let mut m = Map::new();
        assert_eq!(m.length(), 0);

        m.set(Any::new("key"), Any::new("value"));
        assert_eq!(m.length(), 1);
        assert_eq!(m.0.get(&Any::new("key")).unwrap(), &Any::new("value"));
    }

    #[test]
    fn test_delete() {
        let mut m = Map::new();
        m.set(Any::new("key"), Any::new("value"));
        assert_eq!(m.length(), 1);

        let value = m.delete(&Any::new("key")).unwrap();
        assert_eq!(value, Any::new("value"));
        assert_eq!(m.length(), 0);
    }

    #[test]
    fn test_get() {
        let mut m = Map::new();
        m.set(Any::new("key"), Any::new("value"));

        let value = m.get(&Any::new("key")).unwrap();
        assert_eq!(value, &Any::new("value"));
    }

    #[test]
    fn test_get_mut() {
        let mut m = Map::new();
        m.set(Any::new("key"), Any::new("value"));

        let value = m.get_mut(&Any::new("key")).unwrap();
        assert_eq!(value, &Any::new("value"));
    }

    #[test]
    fn test_length() {
        let mut m = Map::new();
        assert_eq!(m.length(), 0);

        m.set(Any::new("key"), Any::new("value"));
        assert_eq!(m.length(), 1);

        m.set(Any::new("key2"), Any::new("value2"));
        assert_eq!(m.length(), 2);
    }

    #[test]
    fn test_is_empty() {
        let mut m = Map::new();
        assert!(m.is_empty());

        m.set(Any::new("key"), Any::new("value"));
        assert!(!m.is_empty());
    }
}

/// castable trait
pub trait AutoCast:
    ToInteger + ToFloat + ToArray + ToMap + ToBoolean + ToStr + ToPair + ToFunction + ToObject
{
}

impl<
        T: ToInteger
            + ToFloat
            + ToArray
            + ToMap
            + ToBoolean
            + ToStr
            + ToPair
            + ToFunction
            + ToObject,
    > AutoCast for T
{
}

/// Javascript-like object type
///
/// - **Reference semantics**: `clone()` copies only the handle, so every clone refers to the same object.
///   Use [`Object::deep_clone`] to make an independent copy (like `structuredClone`).
/// - Property keys are normalized to strings. (`obj[1]` and `obj["1"]` are the same property.)
/// - Properties are kept in insertion order.
/// - Properties that are not found on the object itself are looked up along the prototype chain.
/// - Equality and hashing are based on reference identity, as in Javascript.
///
/// # Safety notes
/// Internally, the object is shared through `Rc<UnsafeCell<...>>` so that properties can be
/// assigned through an index expression (`obj["x"] = value`) even on a shared handle.
/// Like [`Function`], it is meant to be used in a single thread.
/// Do not keep a reference obtained by indexing (`&obj["x"]`) while the same property is
/// deleted through another handle of the same object.
/**
```rust
use anyrust::*;

let mut person = object!{ name: "John", age: 20 };
person["job"] = any("developer");

let mut alias = person.clone();
alias["age"] = any(21);

assert_eq!(person["age"], any(21));
assert_eq!(person.keys(), array!["name", "age", "job"]);
```
*/
pub struct Object(Rc<UnsafeCell<ObjectInner>>);

#[derive(Default)]
struct ObjectInner {
    entries: Vec<(String, Box<Any>)>,
    indices: HashMap<String, usize>,
    proto: Option<Object>,
}

unsafe impl Send for Object {}

unsafe impl Sync for Object {}

impl Clone for Object {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl Default for Object {
    fn default() -> Self {
        Self::new()
    }
}

impl Debug for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

impl PartialEq for Object {
    fn eq(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
}

impl Eq for Object {}

fn property_key(key: impl Into<Any>) -> String {
    key.into().to_str()
}

impl Object {
    /// Creates a new empty object.
    pub fn new() -> Self {
        Self(Rc::new(UnsafeCell::new(ObjectInner::default())))
    }

    /// Creates a new empty object with the specified prototype. (`Object.create(proto)`)
    pub fn create(proto: Option<Object>) -> Self {
        let object = Self::new();
        object.inner_mut().proto = proto;
        object
    }

    fn inner(&self) -> &ObjectInner {
        unsafe { &*self.0.get() }
    }

    #[allow(clippy::mut_from_ref)]
    fn inner_mut(&self) -> &mut ObjectInner {
        unsafe { &mut *self.0.get() }
    }

    pub(crate) fn as_ptr(&self) -> *const () {
        self.0.get() as *const ()
    }

    /// Returns true if both handles refer to the same object.
    pub fn ptr_eq(&self, other: &Object) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// Sets an own property.
    pub fn set(&self, key: impl Into<Any>, value: impl Into<Any>) {
        let key = property_key(key);
        let value = value.into();
        let inner = self.inner_mut();

        match inner.indices.get(&key) {
            Some(&index) => *inner.entries[index].1 = value,
            None => {
                inner.indices.insert(key.clone(), inner.entries.len());
                inner.entries.push((key, Box::new(value)));
            }
        }
    }

    /// Finds a property along the prototype chain.
    pub(crate) fn get_ref(&self, key: &str) -> Option<&Any> {
        let mut current = self;

        loop {
            let inner = current.inner();

            if let Some(&index) = inner.indices.get(key) {
                return Some(&inner.entries[index].1);
            }

            current = inner.proto.as_ref()?;
        }
    }

    /// Returns a mutable reference to the own property.
    /// If there is no own property, it is created with the value found in the prototype chain (or null).
    #[allow(clippy::mut_from_ref)]
    pub(crate) fn get_own_mut_or_insert(&self, key: String) -> &mut Any {
        if !self.inner().indices.contains_key(&key) {
            let inherited = self.get_ref(&key).cloned().unwrap_or_else(|| null.clone());
            self.set(key.clone(), inherited);
        }

        let inner = self.inner_mut();
        let index = inner.indices[&key];
        &mut inner.entries[index].1
    }

    /// Gets a property. If not found in the object itself, the prototype chain is searched.
    /// Returns null if the property does not exist.
    pub fn get(&self, key: impl Into<Any>) -> Any {
        self.get_ref(&property_key(key))
            .cloned()
            .unwrap_or_else(|| null.clone())
    }

    /// Gets an own property, without searching the prototype chain.
    pub fn get_own(&self, key: impl Into<Any>) -> Any {
        let inner = self.inner();
        inner
            .indices
            .get(&property_key(key))
            .map(|&index| (*inner.entries[index].1).clone())
            .unwrap_or_else(|| null.clone())
    }

    /// Returns true if the property exists in the object or its prototype chain. (`key in obj`)
    pub fn has(&self, key: impl Into<Any>) -> bool {
        self.get_ref(&property_key(key)).is_some()
    }

    /// Returns true if the object itself has the property. (`Object.hasOwn(obj, key)`)
    pub fn has_own(&self, key: impl Into<Any>) -> bool {
        self.inner().indices.contains_key(&property_key(key))
    }

    /// Deletes an own property and returns its value. Returns null if it does not exist.
    pub fn delete(&self, key: impl Into<Any>) -> Any {
        let key = property_key(key);
        let inner = self.inner_mut();

        match inner.indices.remove(&key) {
            Some(index) => {
                let (_, value) = inner.entries.remove(index);
                for i in inner.indices.values_mut() {
                    if *i > index {
                        *i -= 1;
                    }
                }
                *value
            }
            None => null.clone(),
        }
    }

    pub(crate) fn own_entries(&self) -> Vec<(Any, Any)> {
        self.inner()
            .entries
            .iter()
            .map(|(key, value)| (Any::from(key.clone()), (**value).clone()))
            .collect()
    }

    /// Returns an array of own property keys, in insertion order. (`Object.keys`)
    pub fn keys(&self) -> Array {
        self.own_entries()
            .into_iter()
            .map(|(key, _)| key)
            .collect::<Vec<_>>()
            .into()
    }

    /// Returns an array of own property values, in insertion order. (`Object.values`)
    pub fn values(&self) -> Array {
        self.own_entries()
            .into_iter()
            .map(|(_, value)| value)
            .collect::<Vec<_>>()
            .into()
    }

    /// Returns an array of own `[key, value]` arrays, in insertion order. (`Object.entries`)
    pub fn entries(&self) -> Array {
        self.own_entries()
            .into_iter()
            .map(|(key, value)| Any::from(Array::from(vec![key, value])))
            .collect::<Vec<_>>()
            .into()
    }

    /// Returns the number of own properties.
    pub fn length(&self) -> usize {
        self.inner().entries.len()
    }

    /// Returns true if the object has no own properties.
    pub fn is_empty(&self) -> bool {
        self.inner().entries.is_empty()
    }

    /// Returns the prototype of the object. (`Object.getPrototypeOf`)
    pub fn get_prototype_of(&self) -> Option<Object> {
        self.inner().proto.clone()
    }

    /// Sets the prototype of the object. (`Object.setPrototypeOf`)
    ///
    /// Returns false (and does nothing) if it would make a cyclic prototype chain.
    pub fn set_prototype_of(&self, proto: Option<Object>) -> bool {
        let mut current = proto.clone();
        while let Some(object) = current {
            if object.ptr_eq(self) {
                return false;
            }
            current = object.get_prototype_of();
        }

        self.inner_mut().proto = proto;
        true
    }

    /// Creates a deep copy of the object. (like `structuredClone`)
    ///
    /// Own properties are copied recursively, and circular references are preserved in the copy.
    /// The prototype is shared, not copied.
    pub fn deep_clone(&self) -> Object {
        self.deep_clone_with(&mut HashMap::new())
    }

    fn deep_clone_with(&self, copied: &mut HashMap<*const (), Object>) -> Object {
        if let Some(object) = copied.get(&self.as_ptr()) {
            return object.clone();
        }

        let object = Object::create(self.get_prototype_of());
        copied.insert(self.as_ptr(), object.clone());

        for (key, value) in self.own_entries() {
            object.set(key, deep_clone_any(&value, copied));
        }

        object
    }
}

fn deep_clone_any(value: &Any, copied: &mut HashMap<*const (), Object>) -> Any {
    if value.is_object() {
        Any::from(value.data.to_object_ref().deep_clone_with(copied))
    } else if value.is_array() {
        let array = value.data.to_array_ref();
        Any::from(Array::from(
            array
                .0
                .iter()
                .map(|e| deep_clone_any(e, copied))
                .collect::<Vec<_>>(),
        ))
    } else if value.is_map() {
        let map = value.data.to_map_ref();
        Any::from(Map::from(
            map.0
                .iter()
                .map(|(k, v)| (k.clone(), deep_clone_any(v, copied)))
                .collect::<HashMap<_, _>>(),
        ))
    } else {
        value.clone()
    }
}

thread_local! {
    static VISITING_OBJECTS: RefCell<Vec<*const ()>> = const { RefCell::new(Vec::new()) };
}

#[cfg(test)]
mod test_object {
    use super::*;

    #[test]
    fn test_set_get() {
        let object = Object::new();
        object.set("name", "John");
        object.set(1, 2);

        assert_eq!(object.get("name"), Any::from("John"));
        assert_eq!(object.get("1"), Any::new(2));
        assert_eq!(object.get(1), Any::new(2));
        assert_eq!(object.get("none"), Any::from(_null));
    }

    #[test]
    fn test_reference_semantics() {
        let a = Object::new();
        let b = a.clone();
        b.set("x", 1);

        assert_eq!(a.get("x"), Any::new(1));
        assert!(a.ptr_eq(&b));
        assert_eq!(a, b);
        assert_ne!(a, Object::new());
    }

    #[test]
    fn test_insertion_order() {
        let object = Object::new();
        object.set("b", 1);
        object.set("a", 2);
        object.set("c", 3);
        object.set("a", 4);

        assert_eq!(object.keys(), Array::from(vec![any("b"), any("a"), any("c")]));
        assert_eq!(object.values(), Array::from(vec![any(1), any(4), any(3)]));
        assert_eq!(object.to_str(), "{b: 1, a: 4, c: 3}");
    }

    #[test]
    fn test_delete() {
        let object = Object::new();
        object.set("a", 1);
        object.set("b", 2);
        object.set("c", 3);

        assert_eq!(object.delete("b"), Any::new(2));
        assert_eq!(object.delete("b"), Any::from(_null));
        assert_eq!(object.keys(), Array::from(vec![any("a"), any("c")]));
        assert_eq!(object.get("c"), Any::new(3));
        assert_eq!(object.length(), 2);
    }

    #[test]
    fn test_has() {
        let proto = Object::new();
        proto.set("inherited", 1);
        let object = Object::create(Some(proto));
        object.set("own", 2);

        assert!(object.has("own"));
        assert!(object.has("inherited"));
        assert!(!object.has("none"));
        assert!(object.has_own("own"));
        assert!(!object.has_own("inherited"));
    }

    #[test]
    fn test_prototype_chain() {
        let grand = Object::new();
        grand.set("a", "grand");
        let parent = Object::create(Some(grand.clone()));
        parent.set("b", "parent");
        let child = Object::create(Some(parent.clone()));

        assert_eq!(child.get("a"), Any::from("grand"));
        assert_eq!(child.get("b"), Any::from("parent"));
        assert_eq!(child.get_own("a"), Any::from(_null));

        // shadowing
        child.set("a", "child");
        assert_eq!(child.get("a"), Any::from("child"));
        assert_eq!(grand.get("a"), Any::from("grand"));

        // prototype changes are visible
        grand.set("c", 3);
        assert_eq!(child.get("c"), Any::new(3));

        assert!(child.get_prototype_of().unwrap().ptr_eq(&parent));
    }

    #[test]
    fn test_cyclic_prototype() {
        let a = Object::new();
        let b = Object::create(Some(a.clone()));

        assert!(!a.set_prototype_of(Some(b.clone())));
        assert!(!a.set_prototype_of(Some(a.clone())));
        assert!(a.get_prototype_of().is_none());
        assert!(b.set_prototype_of(None));
    }

    #[test]
    fn test_deep_clone() {
        let inner = Object::new();
        inner.set("x", 1);
        let object = Object::new();
        object.set("inner", inner.clone());
        object.set("list", Array::from(vec![Any::from(inner.clone())]));
        object.set("self", object.clone());

        let copied = object.deep_clone();
        assert!(!copied.ptr_eq(&object));

        let copied_inner = copied.get("inner").to_object();
        assert!(!copied_inner.ptr_eq(&inner));
        copied_inner.set("x", 2);
        assert_eq!(inner.get("x"), Any::new(1));

        // the same object is copied once
        assert!(copied.get("list")[0].to_object().ptr_eq(&copied_inner));
        // circular references point to the copy
        assert!(copied.get("self").to_object().ptr_eq(&copied));
    }

    #[test]
    fn test_circular_to_str() {
        let object = Object::new();
        object.set("a", 1);
        object.set("self", object.clone());

        assert_eq!(object.to_str(), "{a: 1, self: [Circular]}");
    }
}

/// Trait for casting: Defines how to convert when cast to an integer.
pub trait ToInteger {
    fn to_integer(&self) -> i64;
}

/// Trait for casting: Defines how to convert when cast to a float.
pub trait ToFloat {
    fn to_float(&self) -> f64;
}

/// Trait for casting: Defines how to convert when cast to a string.
pub trait ToStr {
    fn to_str(&self) -> String;
}

/// Trait for casting: Defines how to convert when cast to an array.
pub trait ToArray {
    fn to_array(&self) -> Array;

    fn to_array_ref(&self) -> &Array {
        &EMPTY_ARRAY
    }

    fn to_array_mut(&mut self) -> &mut Array {
        unreachable!()
    }
}

/// Trait for casting: Defines how to convert when cast to a map.
pub trait ToMap {
    fn to_map(&self) -> Map;

    fn to_map_ref(&self) -> &Map {
        &EMPTY_MAP
    }

    fn to_map_mut(&mut self) -> &mut Map {
        unreachable!()
    }
}

/// Trait for casting: Defines how to convert when cast to a Pair.
pub trait ToPair {
    fn to_pair(&self) -> Pair {
        Pair::new(null.clone(), null.clone())
    }
}

/// Trait for casting: Defines how to convert when cast to a boolean.
pub trait ToBoolean {
    fn to_boolean(&self) -> bool;
}

/// Trait for casting: Defines how to convert when cast to a function.
pub trait ToFunction {
    fn to_function(&self) -> Function {
        Function::new(|_| Any::from(_null), 0)
    }
}

/// Trait for casting: Defines how to convert when cast to an object.
pub trait ToObject {
    fn to_object(&self) -> Object {
        Object::new()
    }

    fn to_object_ref(&self) -> &Object {
        &EMPTY_OBJECT
    }
}

impl Display for Any {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.data)
    }
}

/// array 트레잇 구현
impl PartialEq for Array {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for Array {}

impl<T> From<Vec<T>> for Any
where
    T: Anyable,
{
    fn from(value: Vec<T>) -> Self {
        Any::new(Array(value.into_iter().map(|v| Any::new(v)).collect()))
    }
}

impl From<Array> for Any {
    fn from(array: Array) -> Self {
        Any::new(array)
    }
}

impl From<Vec<Any>> for Array {
    fn from(vec: Vec<Any>) -> Self {
        Self(vec)
    }
}

impl Display for Array {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut result = String::from("[");
        for (i, item) in self.0.iter().enumerate() {
            if i > 0 {
                result.push_str(", ");
            }
            result.push_str(&item.to_string());
        }
        result.push(']');
        write!(f, "{}", result)
    }
}

impl ToArray for Array {
    fn to_array(&self) -> Array {
        self.clone()
    }

    fn to_array_ref(&self) -> &Array {
        self
    }

    fn to_array_mut(&mut self) -> &mut Array {
        self
    }
}

impl ToMap for Array {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for Array {
    fn to_boolean(&self) -> bool {
        true
    }
}

impl ToInteger for Array {
    fn to_integer(&self) -> i64 {
        0
    }
}

impl ToFloat for Array {
    fn to_float(&self) -> f64 {
        0.0
    }
}

impl ToStr for Array {
    fn to_str(&self) -> String {
        let mut result = String::from("[");
        for (i, item) in self.0.iter().enumerate() {
            if i > 0 {
                result.push_str(", ");
            }
            result.push_str(&item.to_string());
        }
        result.push(']');
        result
    }
}

impl ToPair for Array {
    fn to_pair(&self) -> Pair {
        let lhs = self.0.first().unwrap_or(&null).clone();
        let rhs = self.0.get(1).unwrap_or(&null).clone();
        Pair::new(lhs, rhs)
    }
}

impl ToFunction for Array {}

impl ToObject for Array {}

// Pair 트레잇 구현
impl From<(Any, Any)> for Pair {
    fn from(value: (Any, Any)) -> Self {
        Pair(value)
    }
}

impl From<Pair> for Any {
    fn from(pair: Pair) -> Self {
        Any::new(pair)
    }
}

impl Display for Pair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.0 .0, self.0 .1)
    }
}

impl ToInteger for Pair {
    fn to_integer(&self) -> i64 {
        0
    }
}

impl ToStr for Pair {
    fn to_str(&self) -> String {
        format!("({}, {})", self.0 .0, self.0 .1)
    }
}

impl ToFloat for Pair {
    fn to_float(&self) -> f64 {
        0.0
    }
}

impl ToArray for Pair {
    fn to_array(&self) -> Array {
        vec![Any::new(self.clone())].into()
    }
}

impl ToMap for Pair {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for Pair {
    fn to_boolean(&self) -> bool {
        true
    }
}

impl ToPair for Pair {
    fn to_pair(&self) -> Pair {
        self.clone()
    }
}

impl ToFunction for Pair {}

impl ToObject for Pair {}

// i8 트레잇 구현
impl From<i8> for Any {
    fn from(value: i8) -> Self {
        Any::new(value)
    }
}

impl ToInteger for i8 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for i8 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for i8 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for i8 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for i8 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for i8 {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for i8 {}

impl ToFunction for i8 {}

impl ToObject for i8 {}
// ---------------

// i16 트레잇 구현
impl From<i16> for Any {
    fn from(value: i16) -> Self {
        Any::new(value)
    }
}

impl ToInteger for i16 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for i16 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for i16 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for i16 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for i16 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for i16 {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for i16 {}

impl ToFunction for i16 {}

impl ToObject for i16 {}
// ---------------

// i32 트레잇 구현
impl From<i32> for Any {
    fn from(value: i32) -> Self {
        Any::new(value)
    }
}

impl ToInteger for i32 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for i32 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for i32 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for i32 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for i32 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for i32 {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for i32 {}

impl ToFunction for i32 {}

impl ToObject for i32 {}
// ---------------

// i64 트레잇 구현
impl From<i64> for Any {
    fn from(value: i64) -> Self {
        Any::new(value)
    }
}

impl ToInteger for i64 {
    fn to_integer(&self) -> i64 {
        *self
    }
}

impl ToStr for i64 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for i64 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for i64 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for i64 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for i64 {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for i64 {}

impl ToFunction for i64 {}

impl ToObject for i64 {}
// ---------------

// isize 트레잇 구현
impl From<isize> for Any {
    fn from(value: isize) -> Self {
        Any::new(value)
    }
}

impl ToInteger for isize {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for isize {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for isize {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for isize {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for isize {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for isize {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for isize {}

impl ToFunction for isize {}

impl ToObject for isize {}
// ---------------

// u8 트레잇 구현
impl From<u8> for Any {
    fn from(value: u8) -> Self {
        Any::new(value)
    }
}

impl ToInteger for u8 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for u8 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for u8 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for u8 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for u8 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for u8 {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for u8 {}

impl ToFunction for u8 {}

impl ToObject for u8 {}
// ---------------

// u16 트레잇 구현
impl From<u16> for Any {
    fn from(value: u16) -> Self {
        Any::new(value)
    }
}

impl ToInteger for u16 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for u16 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for u16 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for u16 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for u16 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for u16 {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for u16 {}

impl ToFunction for u16 {}

impl ToObject for u16 {}
// ---------------

// u32 트레잇 구현
impl From<u32> for Any {
    fn from(value: u32) -> Self {
        Any::new(value)
    }
}

impl ToInteger for u32 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for u32 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for u32 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for u32 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for u32 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for u32 {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for u32 {}

impl ToFunction for u32 {}

impl ToObject for u32 {}
// ---------------

// u64 트레잇 구현
impl From<u64> for Any {
    fn from(value: u64) -> Self {
        Any::new(value)
    }
}

impl ToInteger for u64 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for u64 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for u64 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for u64 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for u64 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for u64 {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for u64 {}

impl ToFunction for u64 {}

impl ToObject for u64 {}
// ---------------

// usize 트레잇 구현
impl From<usize> for Any {
    fn from(value: usize) -> Self {
        Any::new(value)
    }
}

impl ToInteger for usize {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for usize {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for usize {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for usize {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for usize {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for usize {
    fn to_boolean(&self) -> bool {
        *self != 0
    }
}

impl ToPair for usize {}

impl ToFunction for usize {}

impl ToObject for usize {}
// ---------------

// f32 트레잇 구현
impl From<f32> for Any {
    fn from(value: f32) -> Self {
        Any::new(value)
    }
}

impl ToInteger for f32 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for f32 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for f32 {
    fn to_float(&self) -> f64 {
        *self as f64
    }
}

impl ToArray for f32 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for f32 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for f32 {
    fn to_boolean(&self) -> bool {
        *self != 0.0
    }
}

impl ToPair for f32 {}

impl ToFunction for f32 {}

impl ToObject for f32 {}
// ---------------

// f64 트레잇 구현
impl From<f64> for Any {
    fn from(value: f64) -> Self {
        Any::new(value)
    }
}

impl ToInteger for f64 {
    fn to_integer(&self) -> i64 {
        *self as i64
    }
}

impl ToStr for f64 {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for f64 {
    fn to_float(&self) -> f64 {
        *self
    }
}

impl ToArray for f64 {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for f64 {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for f64 {
    fn to_boolean(&self) -> bool {
        *self != 0.0
    }
}

impl ToPair for f64 {}

impl ToFunction for f64 {}

impl ToObject for f64 {}
// ---------------

// 문자 트레잇 구현
impl From<char> for Any {
    fn from(value: char) -> Self {
        Any::new(value.to_string())
    }
}

// 문자열 트레잇 구현
impl From<String> for Any {
    fn from(value: String) -> Self {
        Any::new(value)
    }
}

impl ToInteger for String {
    fn to_integer(&self) -> i64 {
        self.parse().unwrap()
    }
}

impl ToStr for String {
    fn to_str(&self) -> String {
        self.clone()
    }
}

impl ToFloat for String {
    fn to_float(&self) -> f64 {
        self.parse().unwrap()
    }
}

impl ToArray for String {
    fn to_array(&self) -> Array {
        vec![Any::new(self.clone())].into()
    }
}

impl ToMap for String {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for String {
    fn to_boolean(&self) -> bool {
        self.parse().unwrap_or(false)
    }
}

impl ToPair for String {}

impl ToFunction for String {}

impl ToObject for String {}
// ---------------

// 문자열 슬라이스 트레잇 구현
impl From<&str> for Any {
    fn from(value: &str) -> Self {
        Any::new(value.to_string())
    }
}

impl ToInteger for &str {
    fn to_integer(&self) -> i64 {
        self.parse().unwrap()
    }
}

impl ToStr for &str {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for &str {
    fn to_float(&self) -> f64 {
        self.parse().unwrap()
    }
}

impl ToArray for &str {
    fn to_array(&self) -> Array {
        vec![Any::new(self.to_string())].into()
    }
}

impl ToMap for &str {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for &str {
    fn to_boolean(&self) -> bool {
        self.parse().unwrap_or(false)
    }
}

impl ToPair for &str {}

impl ToFunction for &str {}

impl ToObject for &str {}
// ---------------

// 불리언 트레잇 구현
impl From<bool> for Any {
    fn from(value: bool) -> Self {
        Any::new(value)
    }
}

impl ToInteger for bool {
    fn to_integer(&self) -> i64 {
        if *self {
            1
        } else {
            0
        }
    }
}

impl ToStr for bool {
    fn to_str(&self) -> String {
        self.to_string()
    }
}

impl ToFloat for bool {
    fn to_float(&self) -> f64 {
        if *self {
            1.0
        } else {
            0.0
        }
    }
}

impl ToArray for bool {
    fn to_array(&self) -> Array {
        vec![Any::new(*self)].into()
    }
}

impl ToMap for bool {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for bool {
    fn to_boolean(&self) -> bool {
        *self
    }
}

impl ToPair for bool {}

impl ToFunction for bool {}

impl ToObject for bool {}
// ---------------

// Map 트레잇 구현
impl PartialEq for Map {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for Map {}

impl From<HashMap<Any, Any>> for Any {
    fn from(value: HashMap<Any, Any>) -> Self {
        Any::new(Map(value))
    }
}

impl From<HashMap<Any, Any>> for Map {
    fn from(value: HashMap<Any, Any>) -> Self {
        Map(value)
    }
}

impl From<Map> for Any {
    fn from(value: Map) -> Self {
        Any::new(value)
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

impl ToInteger for Map {
    fn to_integer(&self) -> i64 {
        0_i64
    }
}

impl ToStr for Map {
    fn to_str(&self) -> String {
        let mut result = String::from("{");

        for (i, (key, value)) in self.0.iter().enumerate() {
            if i > 0 {
                result.push_str(", ");
            }

            result.push_str(&key.to_str());
            result.push_str(": ");
            result.push_str(&value.to_str());
        }

        result.push('}');

        result
    }
}

impl ToFloat for Map {
    fn to_float(&self) -> f64 {
        0 as f64
    }
}

impl ToArray for Map {
    fn to_array(&self) -> Array {
        vec![Any::new(self.clone())].into()
    }
}

impl ToMap for Map {
    fn to_map(&self) -> Map {
        self.clone()
    }

    fn to_map_ref(&self) -> &Map {
        self
    }

    fn to_map_mut(&mut self) -> &mut Map {
        self
    }
}

impl ToBoolean for Map {
    fn to_boolean(&self) -> bool {
        true
    }
}

impl ToPair for Map {}

impl ToFunction for Map {}

impl ToObject for Map {
    fn to_object(&self) -> Object {
        let object = Object::new();
        for (key, value) in self.0.iter() {
            object.set(key.clone(), value.clone());
        }
        object
    }
}
// ---------------

// Object 트레잇 구현
impl From<Object> for Any {
    fn from(value: Object) -> Self {
        Any::new(value)
    }
}

impl Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

impl ToInteger for Object {
    fn to_integer(&self) -> i64 {
        0_i64
    }
}

impl ToStr for Object {
    fn to_str(&self) -> String {
        let ptr = self.as_ptr();

        if VISITING_OBJECTS.with(|visiting| visiting.borrow().contains(&ptr)) {
            return "[Circular]".to_string();
        }

        VISITING_OBJECTS.with(|visiting| visiting.borrow_mut().push(ptr));

        let mut result = String::from("{");

        for (i, (key, value)) in self.own_entries().iter().enumerate() {
            if i > 0 {
                result.push_str(", ");
            }

            result.push_str(&key.to_str());
            result.push_str(": ");
            result.push_str(&value.to_str());
        }

        result.push('}');

        VISITING_OBJECTS.with(|visiting| {
            visiting.borrow_mut().pop();
        });

        result
    }
}

impl ToFloat for Object {
    fn to_float(&self) -> f64 {
        0 as f64
    }
}

impl ToArray for Object {
    fn to_array(&self) -> Array {
        vec![Any::new(self.clone())].into()
    }
}

impl ToMap for Object {
    fn to_map(&self) -> Map {
        Map::from(self.own_entries().into_iter().collect::<HashMap<_, _>>())
    }
}

impl ToBoolean for Object {
    fn to_boolean(&self) -> bool {
        true
    }
}

impl ToPair for Object {}

impl ToFunction for Object {}

impl ToObject for Object {
    fn to_object(&self) -> Object {
        self.clone()
    }

    fn to_object_ref(&self) -> &Object {
        self
    }
}
// ---------------

// Null 트레잇 구현
impl From<Null> for Any {
    fn from(value: Null) -> Self {
        Any::new(value)
    }
}

impl ToInteger for Null {
    fn to_integer(&self) -> i64 {
        0_i64
    }
}

impl ToStr for Null {
    fn to_str(&self) -> String {
        String::from("null")
    }
}

impl ToFloat for Null {
    fn to_float(&self) -> f64 {
        0 as f64
    }
}

impl ToArray for Null {
    fn to_array(&self) -> Array {
        vec![].into()
    }
}

impl ToMap for Null {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for Null {
    fn to_boolean(&self) -> bool {
        false
    }
}

impl Display for Null {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "null")
    }
}

impl ToPair for Null {}

impl ToFunction for Null {}

impl ToObject for Null {}
// ---------------

// Function 트레잇 구현

impl From<Function> for Any {
    fn from(value: Function) -> Self {
        Any::new(value)
    }
}

impl ToInteger for Function {
    fn to_integer(&self) -> i64 {
        0_i64
    }
}

impl ToStr for Function {
    fn to_str(&self) -> String {
        String::from("function")
    }
}

impl ToFloat for Function {
    fn to_float(&self) -> f64 {
        0 as f64
    }
}

impl ToArray for Function {
    fn to_array(&self) -> Array {
        vec![].into()
    }
}

impl ToMap for Function {
    fn to_map(&self) -> Map {
        Map(HashMap::new())
    }
}

impl ToBoolean for Function {
    fn to_boolean(&self) -> bool {
        false
    }
}

impl Display for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "function")
    }
}

impl ToPair for Function {}

impl ToObject for Function {}

impl ToFunction for Function {
    fn to_function(&self) -> Function {
        self.clone()
    }
}

/// type for all
///
/// You can use this to box and save almost any type.
/// It implements all the basic operators or behavior for basic collection types.
/// Because it operates based on dynamic types, you can observe humorous and witty phenomena.
/**
```
use anyrust::*;

let a: Any = any(5);
let b = any("10");
let result = a + b;

println!("result: {result}"); // result: 510
```
*/
#[derive(Debug)]
pub struct Any {
    type_id: std::any::TypeId,
    data: Box<dyn Anyable>,
}

impl Clone for Any {
    fn clone(&self) -> Self {
        Self {
            type_id: self.type_id,
            data: dyn_clone::clone_box(&*self.data),
        }
    }
}

/// Implements basic behavior common to all types.
impl Any {
    /// Create a new Any type.
    pub fn new<T>(value: T) -> Self
    where
        T: Anyable,
    {
        Self {
            type_id: std::any::TypeId::of::<T>(),
            data: Box::new(value),
        }
    }

    /// Returns the TypeId of the stored value.
    pub fn type_id(&self) -> TypeId {
        self.type_id
    }

    // pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
    //     if self.type_id == std::any::TypeId::of::<T>() {
    //         unsafe { Some(&*(self.data.as_ref() as *const dyn std::any::Any as *const T)) }
    //     } else {
    //         None
    //     }
    // }

    // pub fn downcast_mut<T: 'static>(&mut self) -> Option<&mut T> {
    //     if self.type_id == std::any::TypeId::of::<T>() {
    //         unsafe { Some(&mut *(self.data.as_mut() as *mut dyn std::any::Any as *mut T)) }
    //     } else {
    //         None
    //     }
    // }
}

/// Implements type checking for primitive types.
impl Any {
    /// Returns true if the type is an integer.
    pub fn is_integer(&self) -> bool {
        self.type_id == *I8
            || self.type_id == *I16
            || self.type_id == *I32
            || self.type_id == *I64
            || self.type_id == *U8
            || self.type_id == *U16
            || self.type_id == *U32
            || self.type_id == *U64
            || self.type_id == *ISIZE
            || self.type_id == *USIZE
    }

    /// Returns true if the type is a float.
    pub fn is_float(&self) -> bool {
        self.type_id == *F32 || self.type_id == *F64
    }

    /// Returns true if the type is a number.
    pub fn is_number(&self) -> bool {
        self.is_integer() || self.is_float()
    }

    /// Returns true if the type is NaN.
    pub fn is_nan(&self) -> bool {
        self.is_float() && self.data.to_float().is_nan()
    }

    /// Returns true if the type is a string.
    pub fn is_string(&self) -> bool {
        self.type_id == *STRING || self.type_id == *STR
    }

    /// Returns true if the type is an array.
    pub fn is_array(&self) -> bool {
        self.type_id == *ARRAY
    }

    /// Returns true if the type is a map.
    pub fn is_map(&self) -> bool {
        self.type_id == *MAP
    }

    /// Returns true if the type is null.
    pub fn is_null(&self) -> bool {
        self.type_id == *NULL
    }

    /// Returns true if the type is a boolean.
    pub fn is_boolean(&self) -> bool {
        self.type_id == *BOOL
    }

    /// Returns true if the type is a function.
    pub fn is_function(&self) -> bool {
        self.type_id == *FUNCTION
    }

    /// Returns true if the type is a pair.
    pub fn is_pair(&self) -> bool {
        self.type_id == *PAIR
    }

    /// Returns true if the type is an object.
    pub fn is_object(&self) -> bool {
        self.type_id == *OBJECT
    }
}

/// Implements the `typeof` operator of Javascript.
impl Any {
    /// Returns the type name of the value as a string, like Javascript's `typeof` operator.
    ///
    /// - integer, float => `"number"`
    /// - string => `"string"`
    /// - boolean => `"boolean"`
    /// - function => `"function"`
    /// - array, map, pair, null => `"object"`
    ///
    /// (`typeof` is a reserved keyword in Rust, so it is named `type_of`.)
    /**
    ```rust
    use anyrust::*;

    assert_eq!(any(1).type_of(), any("number"));
    assert_eq!(any("foo").type_of(), any("string"));
    assert_eq!(array![1, 2].type_of(), any("object"));
    ```
    */
    pub fn type_of(&self) -> Any {
        let type_name = if self.is_number() {
            "number"
        } else if self.is_string() {
            "string"
        } else if self.is_boolean() {
            "boolean"
        } else if self.is_function() {
            "function"
        } else {
            "object"
        };

        Any::from(type_name)
    }
}

#[cfg(test)]
mod test_type_of_for_any {
    use super::*;

    #[test]
    fn test_type_of() {
        struct TestCase {
            name: String,
            value: Any,
            result: Any,
        }

        let test_cases = vec![
            TestCase {
                name: "integer".to_string(),
                value: Any::new(1),
                result: Any::from("number"),
            },
            TestCase {
                name: "unsigned integer".to_string(),
                value: Any::new(1_u8),
                result: Any::from("number"),
            },
            TestCase {
                name: "float".to_string(),
                value: Any::new(1.5),
                result: Any::from("number"),
            },
            TestCase {
                name: "NaN".to_string(),
                value: Any::new(f64::NAN),
                result: Any::from("number"),
            },
            TestCase {
                name: "str".to_string(),
                value: Any::new("foo"),
                result: Any::from("string"),
            },
            TestCase {
                name: "string".to_string(),
                value: Any::new("foo".to_string()),
                result: Any::from("string"),
            },
            TestCase {
                name: "boolean".to_string(),
                value: Any::new(true),
                result: Any::from("boolean"),
            },
            TestCase {
                name: "function".to_string(),
                value: Any::from(Function::new(|_| Any::from(_null), 0)),
                result: Any::from("function"),
            },
            TestCase {
                name: "array".to_string(),
                value: Any::from(Array::new()),
                result: Any::from("object"),
            },
            TestCase {
                name: "map".to_string(),
                value: Any::from(Map::new()),
                result: Any::from("object"),
            },
            TestCase {
                name: "pair".to_string(),
                value: Any::from(Pair::new(1, 2)),
                result: Any::from("object"),
            },
            TestCase {
                name: "null".to_string(),
                value: Any::from(_null),
                result: Any::from("object"),
            },
        ];

        for test_case in test_cases {
            let result = test_case.value.type_of();
            assert_eq!(result, test_case.result, "TC: {}", test_case.name);
        }
    }
}

/// Implements type conversion functionality for primitive types.
impl Any {
    /// Converts the type to an integer.
    pub fn to_integer(&self) -> i64 {
        self.data.to_integer()
    }

    /// Converts the type to a float.
    pub fn to_float(&self) -> f64 {
        self.data.to_float()
    }

    /// Converts the type to a string.
    pub fn to_str(&self) -> String {
        self.data.to_str()
    }

    /// Converts the type to an array.
    pub fn to_array(&self) -> Array {
        self.data.to_array()
    }

    /// Converts the type to a map.
    pub fn to_map(&self) -> Map {
        self.data.to_map()
    }

    /// Converts the type to a boolean.
    pub fn to_boolean(&self) -> bool {
        self.data.to_boolean()
    }

    /// Converts the type to a pair.
    pub fn to_pair(&self) -> Pair {
        self.data.to_pair()
    }

    /// Converts the type to a function.
    pub fn to_function(&self) -> Function {
        self.data.to_function()
    }

    /// Converts the type to an object.
    ///
    /// If the value is an object, the returned handle refers to the same object.
    pub fn to_object(&self) -> Object {
        self.data.to_object()
    }
}

#[cfg(test)]
mod test_type_check_for_any {
    use super::*;

    #[test]
    fn test_is_integer() {
        let a = Any::new(5_i64);
        assert!(a.is_integer());

        let a = Any::new(5_u64);
        assert!(a.is_integer());

        let a = Any::new(5_i32);
        assert!(a.is_integer());

        let a = Any::new(5_u32);
        assert!(a.is_integer());

        let a = Any::new(5_i16);
        assert!(a.is_integer());

        let a = Any::new(5_u16);
        assert!(a.is_integer());

        let a = Any::new(5_i8);
        assert!(a.is_integer());

        let a = Any::new(5_u8);
        assert!(a.is_integer());

        let a = Any::new(5_isize);
        assert!(a.is_integer());

        let a = Any::new(5_usize);
        assert!(a.is_integer());

        let a = Any::new(5.0);
        assert!(!a.is_integer());

        let a = Any::new("5");
        assert!(!a.is_integer());

        let a = Any::new("5.0");
        assert!(!a.is_integer());

        let a = Any::new(true);
        assert!(!a.is_integer());

        let a = Any::new(_null);
        assert!(!a.is_integer());

        let a = Any::from(vec![1, 2, 3]);
        assert!(!a.is_integer());

        let a = Any::from(HashMap::new());
        assert!(!a.is_integer());
    }

    #[test]
    fn test_is_float() {
        let a = Any::new(5.0);
        assert!(a.is_float());

        let a = Any::new(5.0_f32);
        assert!(a.is_float());

        let a = Any::new(5.0_f64);
        assert!(a.is_float());

        let a = Any::new(5);
        assert!(!a.is_float());

        let a = Any::new("5");
        assert!(!a.is_float());

        let a = Any::new("5.0");
        assert!(!a.is_float());

        let a = Any::new(true);
        assert!(!a.is_float());

        let a = Any::new(_null);
        assert!(!a.is_float());

        let a = Any::from(vec![1, 2, 3]);
        assert!(!a.is_float());

        let a = Any::from(HashMap::new());
        assert!(!a.is_float());
    }

    #[test]
    fn test_is_number() {
        let a = Any::new(5.0);
        assert!(a.is_number());

        let a = Any::new(5.0_f32);
        assert!(a.is_number());

        let a = Any::new(5.0_f64);
        assert!(a.is_number());

        let a = Any::new(5);
        assert!(a.is_number());

        let a = Any::new("5");
        assert!(!a.is_number());

        let a = Any::new("5.0");
        assert!(!a.is_number());

        let a = Any::new(true);
        assert!(!a.is_number());

        let a = Any::new(_null);
        assert!(!a.is_number());

        let a = Any::from(vec![1, 2, 3]);
        assert!(!a.is_number());

        let a = Any::from(HashMap::new());
        assert!(!a.is_number());
    }

    #[test]
    fn test_is_nan() {
        let a = Any::new(f64::NAN);
        assert!(a.is_nan());

        let a = Any::new(5.0);
        assert!(!a.is_nan());

        let a = Any::new(5);
        assert!(!a.is_nan());

        let a = Any::new("5");
        assert!(!a.is_nan());

        let a = Any::new("5.0");
        assert!(!a.is_nan());

        let a = Any::new(true);
        assert!(!a.is_nan());

        let a = Any::new(_null);
        assert!(!a.is_nan());

        let a = Any::from(vec![1, 2, 3]);
        assert!(!a.is_nan());

        let a = Any::from(HashMap::new());
        assert!(!a.is_nan());
    }

    #[test]
    fn test_is_string() {
        let a = Any::new("5");
        assert!(a.is_string());

        let a = Any::new("5.0");
        assert!(a.is_string());

        let a = Any::new(5.0);
        assert!(!a.is_string());

        let a = Any::new(5);
        assert!(!a.is_string());

        let a = Any::new(true);
        assert!(!a.is_string());

        let a = Any::new(_null);
        assert!(!a.is_string());

        let a = Any::from(vec![1, 2, 3]);
        assert!(!a.is_string());

        let a = Any::from(HashMap::new());
        assert!(!a.is_string());
    }

    #[test]
    fn test_is_array() {
        let a = Any::from(vec![1, 2, 3]);
        assert!(a.is_array());

        let a = Any::from(HashMap::new());
        assert!(!a.is_array());

        let a = Any::new("5");
        assert!(!a.is_array());

        let a = Any::new("5.0");
        assert!(!a.is_array());

        let a = Any::new(5.0);
        assert!(!a.is_array());

        let a = Any::new(5);
        assert!(!a.is_array());

        let a = Any::new(true);
        assert!(!a.is_array());

        let a = Any::new(_null);
        assert!(!a.is_array());
    }

    #[test]
    fn test_is_map() {
        let a = Any::from(HashMap::new());
        assert!(a.is_map());

        let a = Any::from(vec![1, 2, 3]);
        assert!(!a.is_map());

        let a = Any::new("5");
        assert!(!a.is_map());

        let a = Any::new("5.0");
        assert!(!a.is_map());

        let a = Any::new(5.0);
        assert!(!a.is_map());

        let a = Any::new(5);
        assert!(!a.is_map());

        let a = Any::new(true);
        assert!(!a.is_map());

        let a = Any::new(_null);
        assert!(!a.is_map());
    }

    #[test]
    fn test_is_null() {
        let a = Any::new(_null);
        assert!(a.is_null());

        let a = Any::from(HashMap::new());
        assert!(!a.is_null());

        let a = Any::from(vec![1, 2, 3]);
        assert!(!a.is_null());

        let a = Any::new("5");
        assert!(!a.is_null());

        let a = Any::new("5.0");
        assert!(!a.is_null());

        let a = Any::new(5.0);
        assert!(!a.is_null());

        let a = Any::new(5);
        assert!(!a.is_null());

        let a = Any::new(true);
        assert!(!a.is_null());
    }

    #[test]
    fn test_is_boolean() {
        let a = Any::new(true);
        assert!(a.is_boolean());

        let a = Any::new(false);
        assert!(a.is_boolean());

        let a = Any::new(5.0);
        assert!(!a.is_boolean());

        let a = Any::new(5);
        assert!(!a.is_boolean());

        let a = Any::new("5");
        assert!(!a.is_boolean());

        let a = Any::new("5.0");
        assert!(!a.is_boolean());

        let a = Any::new(_null);
        assert!(!a.is_boolean());

        let a = Any::from(vec![1, 2, 3]);
        assert!(!a.is_boolean());

        let a = Any::from(HashMap::new());
        assert!(!a.is_boolean());
    }
}

/// Implements basic behavior for Array objects.
impl Any {
    /// Adds a value to the end of the array.
    pub fn push(&mut self, value: impl Into<Any>) {
        if self.is_array() {
            self.data.to_array_mut().push(value.into())
        }
    }

    /// Removes the last element from the array and returns it.
    pub fn pop(&mut self) -> Option<Any> {
        if self.is_array() {
            self.data.to_array_mut().pop()
        } else {
            None
        }
    }

    /// Adds a value to the beginning of the array.
    pub fn unshift(&mut self, value: impl Into<Any>) {
        if self.is_array() {
            self.data.to_array_mut().unshift(value.into())
        }
    }

    /// Removes the first element from the array and returns it.
    pub fn shift(&mut self) -> Option<Any> {
        if self.is_array() {
            self.data.to_array_mut().shift()
        } else {
            None
        }
    }

    /// Reverses the array.
    pub fn reverse(&mut self) -> Any {
        if self.is_array() {
            self.data.to_array_mut().reverse().clone().into()
        } else {
            Any::from(_null)
        }
    }
}

/// Implements basic behavior for Map objects.
impl Any {
    /// Sets a key-value pair in the map.
    pub fn set(&mut self, key: impl Into<Any>, value: impl Into<Any>) {
        if self.is_map() {
            self.data.to_map_mut().0.insert(key.into(), value.into());
        } else if self.is_object() {
            self.data.to_object_ref().set(key, value);
        }
    }

    /// Gets a value from the map.
    pub fn get(&self, key: impl Into<Any>) -> Any {
        if self.is_map() {
            self.data
                .to_map()
                .0
                .get(&key.into())
                .cloned()
                .unwrap_or_else(|| Any::from(_null))
        } else if self.is_object() {
            self.data.to_object_ref().get(key)
        } else {
            Any::from(_null)
        }
    }

    /// Deletes a key-value pair from the map.
    pub fn delete(&mut self, key: impl Into<Any>) -> Any {
        if self.is_map() {
            self.data
                .to_map_mut()
                .0
                .remove(&key.into())
                .unwrap_or_else(|| Any::from(_null))
        } else if self.is_object() {
            self.data.to_object_ref().delete(key)
        } else {
            Any::from(_null)
        }
    }
}

/// Implements basic behavior for Object objects.
impl Any {
    /// Returns an array of own keys. (`Object.keys`)
    ///
    /// For a map, returns its keys. For other types, returns an empty array.
    pub fn keys(&self) -> Any {
        if self.is_object() {
            self.data.to_object_ref().keys().into()
        } else if self.is_map() {
            Array::from(self.data.to_map_ref().0.keys().cloned().collect::<Vec<_>>()).into()
        } else {
            Array::new().into()
        }
    }

    /// Returns an array of own values. (`Object.values`)
    ///
    /// For a map, returns its values. For other types, returns an empty array.
    pub fn values(&self) -> Any {
        if self.is_object() {
            self.data.to_object_ref().values().into()
        } else if self.is_map() {
            Array::from(self.data.to_map_ref().0.values().cloned().collect::<Vec<_>>()).into()
        } else {
            Array::new().into()
        }
    }

    /// Returns an array of own `[key, value]` arrays. (`Object.entries`)
    ///
    /// For a map, returns its entries. For other types, returns an empty array.
    pub fn entries(&self) -> Any {
        if self.is_object() {
            self.data.to_object_ref().entries().into()
        } else if self.is_map() {
            Array::from(
                self.data
                    .to_map_ref()
                    .0
                    .iter()
                    .map(|(k, v)| Any::from(Array::from(vec![k.clone(), v.clone()])))
                    .collect::<Vec<_>>(),
            )
            .into()
        } else {
            Array::new().into()
        }
    }

    /// Returns true if the key exists. (`key in obj`)
    ///
    /// For an object, the prototype chain is also searched.
    pub fn has(&self, key: impl Into<Any>) -> bool {
        if self.is_object() {
            self.data.to_object_ref().has(key)
        } else if self.is_map() {
            self.data.to_map_ref().0.contains_key(&key.into())
        } else {
            false
        }
    }

    /// Returns true if the object itself has the key. (`Object.hasOwn`)
    pub fn has_own(&self, key: impl Into<Any>) -> bool {
        if self.is_object() {
            self.data.to_object_ref().has_own(key)
        } else {
            self.has(key)
        }
    }

    /// Returns the prototype of the object, or null. (`Object.getPrototypeOf`)
    pub fn get_prototype_of(&self) -> Any {
        if self.is_object() {
            match self.data.to_object_ref().get_prototype_of() {
                Some(proto) => proto.into(),
                None => null.clone(),
            }
        } else {
            null.clone()
        }
    }

    /// Sets the prototype of the object. (`Object.setPrototypeOf`)
    ///
    /// `proto` must be an object or null.
    /// Returns false if it is not applicable or would make a cyclic prototype chain.
    pub fn set_prototype_of(&self, proto: impl Into<Any>) -> bool {
        let proto = proto.into();

        if !self.is_object() {
            return false;
        }

        let proto = if proto.is_object() {
            Some(proto.to_object())
        } else if proto.is_null() {
            None
        } else {
            return false;
        };

        self.data.to_object_ref().set_prototype_of(proto)
    }

    /// Creates a deep copy of the value. (like `structuredClone`)
    ///
    /// Objects are copied recursively instead of sharing the reference.
    pub fn deep_clone(&self) -> Any {
        deep_clone_any(self, &mut HashMap::new())
    }
}

#[cfg(test)]
mod test_object_for_any {
    use super::*;
    use crate as anyrust;

    #[test]
    fn test_object_macro() {
        let a = object! { name: "John", age: 20 };
        let b = object! { "name" => "John", 1 => 20 };
        let empty = object! {};

        assert!(a.is_object());
        assert_eq!(a["name"], Any::from("John"));
        assert_eq!(a["age"], Any::new(20));
        assert_eq!(b[1], Any::new(20));
        assert_eq!(b["1"], Any::new(20));
        assert_eq!(empty.keys(), Any::from(Array::new()));
        assert_eq!(a.type_of(), any("object"));
    }

    #[test]
    fn test_indexer() {
        let mut object = object! {};
        object["a"] = any(1);
        object[2] = any("two");

        assert_eq!(object["a"], any(1));
        assert_eq!(object["2"], any("two"));
        assert_eq!(object["none"], Any::from(_null));

        object["a"] += any(10);
        assert_eq!(object["a"], any(11_i64));
    }

    #[test]
    fn test_indexer_with_prototype() {
        let proto = object! { count: 10 };
        let mut object = Any::from(Object::create(Some(proto.to_object())));

        assert_eq!(object["count"], any(10));

        // assigning creates an own property, and does not change the prototype
        object["count"] += any(1);
        assert_eq!(object["count"], any(11_i64));
        assert_eq!(proto["count"], any(10));
        assert!(object.has_own("count"));
    }

    #[test]
    fn test_reference_semantics() {
        let a = object! { x: 1 };
        let mut b = a.clone();
        b["x"] = any(2);
        b["y"] = any(3);

        assert_eq!(a["x"], any(2));
        assert_eq!(a["y"], any(3));
        assert_eq!(a, b);
        assert_ne!(a, object! { x: 2, y: 3 });

        let mut c = a.deep_clone();
        c["x"] = any(100);
        assert_eq!(a["x"], any(2));
    }

    #[test]
    fn test_nested() {
        let mut object = object! { inner: object!{ value: 1 } };
        object["inner"]["value"] = any(2);
        object["inner"]["new"] = any(3);

        assert_eq!(object["inner"]["value"], any(2));
        assert_eq!(object["inner"]["new"], any(3));
    }

    #[test]
    fn test_store_function() {
        let mut object = object! {};
        object["add"] = function!(a, b => { a + b });

        assert_eq!(object["add"].call(params![1, 2]), any(3_i64));
    }

    #[test]
    fn test_set_get_delete() {
        let mut object = object! {};
        object.set("a", 1);

        assert_eq!(object.get("a"), any(1));
        assert_eq!(object.delete("a"), any(1));
        assert_eq!(object.get("a"), Any::from(_null));
    }

    #[test]
    fn test_keys_values_entries() {
        let object = object! { a: 1, b: 2 };

        assert_eq!(object.keys(), array!["a", "b"]);
        assert_eq!(object.values(), array![1, 2]);
        assert_eq!(object.entries(), array![array!["a", 1], array!["b", 2]]);
    }

    #[test]
    fn test_prototype() {
        let proto = object! { greeting: "hello" };
        let object = object! {};

        assert!(object.get_prototype_of().is_null());
        assert!(object.set_prototype_of(proto.clone()));
        assert_eq!(object.get_prototype_of(), proto);
        assert_eq!(object["greeting"], any("hello"));
        assert!(object.has("greeting"));
        assert!(!object.has_own("greeting"));

        assert!(!proto.set_prototype_of(object.clone()));
        assert!(!object.set_prototype_of(1));
        assert!(object.set_prototype_of(Any::from(_null)));
        assert!(!object.has("greeting"));
    }

    #[test]
    fn test_iterate() {
        let object = object! { a: 1, b: 2 };
        let mut keys = vec![];

        for entry in object {
            keys.push(entry.to_pair().to_tuple().0);
        }

        assert_eq!(keys, vec![any("a"), any("b")]);
    }

    #[test]
    fn test_hash_key() {
        let a = object! {};
        let b = object! {};
        let mut map = map! {};
        map[a.clone()] = any(1);
        map[b.clone()] = any(2);

        assert_eq!(map[a], any(1));
        assert_eq!(map[b], any(2));
    }

    #[test]
    fn test_display() {
        let object = object! { name: "John", list: array![1, 2] };
        assert_eq!(object.to_string(), "{name: John, list: [1, 2]}");
    }
}

/// Implements basic behavior for Collection objects.
impl Any {
    /// Returns the length of the collection.
    pub fn length(&self) -> Any {
        if self.is_array() {
            self.data.to_array().length().into()
        } else if self.is_map() {
            self.data.to_map().length().into()
        } else if self.is_string() {
            self.data.to_string().len().into()
        } else {
            Any::from(_null)
        }
    }

    /// Returns true if the collection is empty.
    pub fn is_empty(&self) -> Any {
        if self.is_array() {
            self.data.to_array().is_empty().into()
        } else if self.is_map() {
            self.data.to_map().is_empty().into()
        } else if self.is_string() {
            self.data.to_string().is_empty().into()
        } else {
            Any::from(_null)
        }
    }
}

/// function operations
impl Any {
    /// Calls the function with the specified arguments.
    ///
    /// The first argument must be an Array object value.
    pub fn call(&self, args: Any) -> Any {
        if self.is_function() {
            self.data.to_function().call(args)
        } else {
            Any::from(_null)
        }
    }

    /// Calls the function with the specified `this`. (`Function.prototype.call`)
    pub fn call_with_this(&self, this: impl Into<Any>, args: Any) -> Any {
        if self.is_function() {
            self.data.to_function().call_with_this(this.into(), args)
        } else {
            Any::from(_null)
        }
    }

    /// Returns a new function whose `this` is fixed to the specified value. (`Function.prototype.bind`)
    ///
    /// Returns null if the value is not a function.
    pub fn bind(&self, this: impl Into<Any>) -> Any {
        if self.is_function() {
            self.data.to_function().bind(this).into()
        } else {
            Any::from(_null)
        }
    }

    /// Calls the method of the object, with the object itself as `this`. (`obj.method(...args)`)
    ///
    /// The method is looked up along the prototype chain.
    /// Returns null if the value is not an object or the property is not a function.
    /**
    ```rust
    use anyrust::*;

    let mut counter = object!{ count: 0 };
    counter["inc"] = method!(this => {
        this["count"] += any(1);
        this["count"].clone()
    });

    counter.invoke("inc", params![]);
    counter.invoke("inc", params![]);
    assert_eq!(counter["count"], any(2_i64));
    ```
    */
    pub fn invoke(&self, key: impl Into<Any>, args: Any) -> Any {
        if self.is_object() {
            let method = self.data.to_object_ref().get(key);
            method.call_with_this(self.clone(), args)
        } else {
            Any::from(_null)
        }
    }
}

#[cfg(test)]
mod test_this_for_any {
    use super::*;
    use crate as anyrust;

    #[test]
    fn test_invoke() {
        let mut person = object! { name: "John" };
        person["greet"] = method!(this, greeting => {
            greeting + any(", ") + this["name"].clone()
        });

        assert_eq!(person.invoke("greet", params!["hello"]), any("hello, John"));
        assert_eq!(person.invoke("none", params![]), Any::from(_null));
        assert_eq!(person.invoke("name", params![]), Any::from(_null));
        assert_eq!(any(1).invoke("greet", params![]), Any::from(_null));
    }

    #[test]
    fn test_mutate_this() {
        let mut counter = object! { count: 0 };
        counter["inc"] = method!(this, n => {
            this["count"] += n;
            this["count"].clone()
        });

        assert_eq!(counter.invoke("inc", params![1]), any(1_i64));
        assert_eq!(counter.invoke("inc", params![2]), any(3_i64));
        assert_eq!(counter["count"], any(3_i64));
    }

    #[test]
    fn test_add_property_in_method() {
        let mut object = object! {};
        object["init"] = method!(this => {
            this["a"] = any(1);
            this["b"] = any(2);
            this["c"] = any(3);
            Any::from(_null)
        });

        object.invoke("init", params![]);
        assert_eq!(object.keys(), array!["init", "a", "b", "c"]);
    }

    #[test]
    fn test_method_in_prototype() {
        let mut proto = object! {};
        proto["get_name"] = method!(this => { this["name"].clone() });

        let a = object! { name: "a" };
        let b = object! { name: "b" };
        a.set_prototype_of(proto.clone());
        b.set_prototype_of(proto.clone());

        // `this` is the receiver, not the prototype
        assert_eq!(a.invoke("get_name", params![]), any("a"));
        assert_eq!(b.invoke("get_name", params![]), any("b"));
    }

    #[test]
    fn test_call_with_this() {
        let get_x = method!(this => { this["x"].clone() });
        let object = object! { x: 10 };

        assert_eq!(get_x.call_with_this(object.clone(), params![]), any(10));
        assert_eq!(get_x.call(params![]), Any::from(_null));
    }

    #[test]
    fn test_bind() {
        let get_x = method!(this => { this["x"].clone() });
        let a = object! { x: "a" };
        let b = object! { x: "b" };

        let bound = get_x.bind(a);
        assert_eq!(bound.call(params![]), any("a"));
        // bound `this` cannot be overridden
        assert_eq!(bound.call_with_this(b.clone(), params![]), any("a"));

        let mut b = b;
        b["get_x"] = bound;
        assert_eq!(b.invoke("get_x", params![]), any("a"));
    }

    #[test]
    fn test_function_ignores_this() {
        let mut object = object! {};
        object["add"] = function!(a, b => { a + b });

        assert_eq!(object.invoke("add", params![1, 2]), any(3_i64));
    }

    #[test]
    fn test_composite_keeps_this() {
        let get_x = method!(this => { this["x"].clone() });
        let double = function!(n => { n * any(2) });
        let mut object = object! { x: 21 };
        object["f"] = get_x >> double;

        assert_eq!(object.invoke("f", params![]), any(42_i64));
    }

    #[test]
    fn test_args_count() {
        let f = method!(this, a, b => { a + b });
        assert_eq!(f.to_function().args_count(), 2);
    }
}

pub(crate) static I8: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<i8>());
pub(crate) static I16: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<i16>());
pub(crate) static I32: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<i32>());
pub(crate) static I64: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<i64>());
pub(crate) static ISIZE: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<isize>());
pub(crate) static U8: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<u8>());
pub(crate) static U16: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<u16>());
pub(crate) static U32: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<u32>());
pub(crate) static U64: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<u64>());
pub(crate) static USIZE: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<usize>());
pub(crate) static F32: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<f32>());
pub(crate) static F64: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<f64>());
pub(crate) static STRING: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<String>());
pub(crate) static STR: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<&str>());
pub(crate) static BOOL: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<bool>());
pub(crate) static ARRAY: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<Array>());
pub(crate) static MAP: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<Map>());
pub(crate) static NULL: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<Null>());
pub(crate) static FUNCTION: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<Function>());
pub(crate) static PAIR: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<Pair>());
pub(crate) static OBJECT: LazyLock<TypeId> = LazyLock::new(|| TypeId::of::<Object>());

/// value of Null type
pub static null: LazyLock<Any> = LazyLock::new(|| Any::new(_null));
static EMPTY_ARRAY: LazyLock<Array> = LazyLock::new(|| Array(vec![]));
static EMPTY_MAP: LazyLock<Map> = LazyLock::new(|| Map(HashMap::new()));
static EMPTY_OBJECT: LazyLock<Object> = LazyLock::new(Object::new);

impl Add for Any {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else if self.type_id == other.type_id {
            match self.type_id {
                type_id if type_id == *I8 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *I16 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *I32 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *I64 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *ISIZE => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *U8 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *U16 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *U32 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *U64 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *USIZE => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a + b)
                }
                type_id if type_id == *F32 => {
                    let a = self.data.to_float();
                    let b = other.data.to_float();
                    Any::new(a + b)
                }
                type_id if type_id == *F64 => {
                    let a = self.data.to_float();
                    let b = other.data.to_float();
                    Any::new(a + b)
                }
                type_id if type_id == *STRING => {
                    let mut a = self.data.to_string();
                    let b = other.data.to_string();
                    a.push_str(b.as_str());
                    Any::new(a)
                }
                type_id if type_id == *STR => {
                    let mut a = self.data.to_string();
                    let b = other.data.to_string();
                    a.push_str(b.as_str());
                    Any::new(a)
                }
                type_id if type_id == *BOOL => {
                    let a = self.data.to_boolean();
                    let b = other.data.to_boolean();
                    Any::new(a || b)
                }
                // TODO: ARRAY, MAP
                type_id if type_id == *ARRAY => {
                    let a = self.data.to_array();
                    let b = other.data.to_array();
                    let mut result = a.clone();
                    result.0.extend(b.0.clone());
                    Any::new(result)
                }
                _ => {
                    let a = self.data.to_string();
                    let b = other.data.to_string();
                    Any::new(a + &b)
                }
            }
        } else if self.type_id == *STRING || other.type_id == *STRING {
            let a = self.data.to_string();
            let b = other.data.to_string();
            Any::new(a + &b)
        } else if self.type_id == *STR || other.type_id == *STR {
            let a = self.data.to_string();
            let b = other.data.to_string();
            Any::new(a + &b)
        } else if self.type_id == *F64 || other.type_id == *F64 {
            let a: f64 = self.data.to_float();
            let b = other.data.to_float();
            Any::new(a + b)
        } else if self.type_id == *F32 || other.type_id == *F32 {
            let a: f64 = self.data.to_float();
            let b = other.data.to_float();
            Any::new(a + b)
        } else if self.type_id == *I64 || other.type_id == *I64 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a + b)
        } else if self.type_id == *I32 || other.type_id == *I32 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a + b)
        } else if self.type_id == *I16 || other.type_id == *I16 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a + b)
        } else if self.type_id == *I8 || other.type_id == *I8 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            let result = a + b;
            Any::new(result)
        } else if self.type_id == *U64 || other.type_id == *U64 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a + b)
        } else if self.type_id == *U32 || other.type_id == *U32 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a + b)
        } else if self.type_id == *U16 || other.type_id == *U16 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a + b)
        } else if self.type_id == *U8 || other.type_id == *U8 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a + b)
        } else {
            let a = self.data.to_string();
            let b = other.data.to_string();
            Any::new(a + &b)
        }
    }
}

impl AddAssign for Any {
    fn add_assign(&mut self, other: Self) {
        *self = self.clone() + other;
    }
}

#[cfg(test)]
mod test_add_for_any {
    use super::*;

    #[test]
    fn test_add() {
        struct TestCase {
            name: String,
            a: Any,
            b: Any,
            result: Any,
        }

        let test_cases = vec![
            TestCase {
                name: "i64".to_string(),
                a: Any::new(5_i64),
                b: Any::new(10_i64),
                result: Any::new(15_i64),
            },
            TestCase {
                name: "u64".to_string(),
                a: Any::new(5_u64),
                b: Any::new(10_u64),
                result: Any::new(15_i64),
            },
            TestCase {
                name: "f32".to_string(),
                a: Any::new(5.0_f32),
                b: Any::new(10.0_f32),
                result: Any::new(15.0_f64),
            },
            TestCase {
                name: "f64".to_string(),
                a: Any::new(5.0),
                b: Any::new(10.0),
                result: Any::new(15.0),
            },
            TestCase {
                name: "string".to_string(),
                a: Any::new("5".to_string()),
                b: Any::new("10".to_string()),
                result: Any::new("510".to_string()),
            },
            TestCase {
                name: "str".to_string(),
                a: Any::new("5"),
                b: Any::new("10"),
                result: Any::new("510".to_string()),
            },
        ];

        for test_case in test_cases {
            let result = test_case.a + test_case.b;
            assert_eq!(result, test_case.result, "TC: {}", test_case.name);
        }
    }

    #[test]
    fn test_add_assign() {
        let mut a = Any::new(5_i64);
        let b = Any::new(10_i64);
        a += b;
        assert_eq!(a, Any::new(15_i64));
    }
}

impl Sub for Any {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else if self.type_id == other.type_id {
            match self.type_id {
                type_id if type_id == *I8 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *I16 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *I32 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *I64 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *ISIZE => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *U8 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *U16 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *U32 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *U64 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *USIZE => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a - b)
                }
                type_id if type_id == *F32 => {
                    let a = self.data.to_float();
                    let b = other.data.to_float();
                    Any::new(a - b)
                }
                type_id if type_id == *F64 => {
                    let a = self.data.to_float();
                    let b = other.data.to_float();
                    Any::new(a - b)
                }
                _ => Any::new(f64::NAN),
            }
        } else if self.type_id == *STRING || other.type_id == *STRING {
            Any::new(f64::NAN)
        } else if self.type_id == *STR || other.type_id == *STR {
            Any::new(f64::NAN)
        } else if self.type_id == *F64 || other.type_id == *F64 {
            let a: f64 = self.data.to_float();
            let b = other.data.to_float();
            Any::new(a - b)
        } else if self.type_id == *F32 || other.type_id == *F32 {
            let a: f64 = self.data.to_float();
            let b = other.data.to_float();
            Any::new(a - b)
        } else if self.type_id == *I64 || other.type_id == *I64 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a - b)
        } else if self.type_id == *I32 || other.type_id == *I32 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a - b)
        } else if self.type_id == *I16 || other.type_id == *I16 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a - b)
        } else if self.type_id == *I8 || other.type_id == *I8 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            let result = a + b;
            Any::new(result)
        } else if self.type_id == *U64 || other.type_id == *U64 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a - b)
        } else if self.type_id == *U32 || other.type_id == *U32 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a - b)
        } else if self.type_id == *U16 || other.type_id == *U16 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a - b)
        } else if self.type_id == *U8 || other.type_id == *U8 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a - b)
        } else {
            Any::new(f64::NAN)
        }
    }
}

impl SubAssign for Any {
    fn sub_assign(&mut self, other: Self) {
        *self = self.clone() - other;
    }
}

#[cfg(test)]
mod test_sub_for_any {
    use super::*;

    #[test]
    fn test_sub() {
        struct TestCase {
            name: String,
            a: Any,
            b: Any,
            result: Any,
        }

        let test_cases = vec![
            TestCase {
                name: "i64".to_string(),
                a: Any::new(5_i64),
                b: Any::new(10_i64),
                result: Any::new(-5_i64),
            },
            TestCase {
                name: "u64".to_string(),
                a: Any::new(5_u64),
                b: Any::new(10_u64),
                result: Any::new(-5_i64),
            },
            TestCase {
                name: "f32".to_string(),
                a: Any::new(5.0_f32),
                b: Any::new(10.0_f32),
                result: Any::new(-5.0_f64),
            },
            TestCase {
                name: "f64".to_string(),
                a: Any::new(5.0),
                b: Any::new(10.0),
                result: Any::new(-5.0),
            },
        ];

        for test_case in test_cases {
            let result = test_case.a - test_case.b;
            assert_eq!(result, test_case.result, "TC: {}", test_case.name);
        }
    }

    #[test]
    fn test_sub_assign() {
        let mut a = Any::new(5_i64);
        let b = Any::new(10_i64);
        a -= b;
        assert_eq!(a, Any::new(-5_i64));
    }
}

impl Neg for Any {
    type Output = Self;

    fn neg(self) -> Self {
        if self.type_id == *I8 {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *I16 {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *I32 {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *I64 {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *ISIZE {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *U8 {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *U16 {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *U32 {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *U64 {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *USIZE {
            let a = self.data.to_integer();
            Any::new(-a)
        } else if self.type_id == *F32 {
            let a = self.data.to_float();
            Any::new(-a)
        } else if self.type_id == *F64 {
            let a = self.data.to_float();
            Any::new(-a)
        } else {
            Any::new(f64::NAN)
        }
    }
}

#[cfg(test)]
mod test_neg_for_any {
    use super::*;

    #[test]
    fn test_neg() {
        struct TestCase {
            name: String,
            a: Any,
            result: Any,
        }

        let test_cases = vec![
            TestCase {
                name: "i64".to_string(),
                a: Any::new(5_i64),
                result: Any::new(-5_i64),
            },
            TestCase {
                name: "u64".to_string(),
                a: Any::new(5_u64),
                result: Any::new(-5_i64),
            },
            TestCase {
                name: "f32".to_string(),
                a: Any::new(5.0_f32),
                result: Any::new(-5.0_f64),
            },
            TestCase {
                name: "f64".to_string(),
                a: Any::new(5.0),
                result: Any::new(-5.0),
            },
        ];

        for test_case in test_cases {
            let result = -test_case.a;
            assert_eq!(result, test_case.result, "TC: {}", test_case.name);
        }
    }
}

impl Mul for Any {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else if self.type_id == other.type_id {
            match self.type_id {
                type_id if type_id == *I8 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *I16 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *I32 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *I64 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *ISIZE => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *U8 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *U16 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *U32 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *U64 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *USIZE => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a * b)
                }
                type_id if type_id == *F32 => {
                    let a = self.data.to_float();
                    let b = other.data.to_float();
                    Any::new(a * b)
                }
                type_id if type_id == *F64 => {
                    let a = self.data.to_float();
                    let b = other.data.to_float();
                    Any::new(a * b)
                }
                _ => Any::new(f64::NAN),
            }
        } else if self.type_id == *STRING || other.type_id == *STRING {
            Any::new(f64::NAN)
        } else if self.type_id == *STR || other.type_id == *STR {
            Any::new(f64::NAN)
        } else if self.type_id == *F64 || other.type_id == *F64 {
            let a: f64 = self.data.to_float();
            let b = other.data.to_float();
            Any::new(a * b)
        } else if self.type_id == *F32 || other.type_id == *F32 {
            let a: f64 = self.data.to_float();
            let b = other.data.to_float();
            Any::new(a * b)
        } else if self.type_id == *I64 || other.type_id == *I64 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a * b)
        } else if self.type_id == *I32 || other.type_id == *I32 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a * b)
        } else if self.type_id == *I16 || other.type_id == *I16 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a * b)
        } else if self.type_id == *I8 || other.type_id == *I8 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            let result = a + b;
            Any::new(result)
        } else if self.type_id == *U64 || other.type_id == *U64 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a * b)
        } else if self.type_id == *U32 || other.type_id == *U32 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a * b)
        } else if self.type_id == *U16 || other.type_id == *U16 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a * b)
        } else if self.type_id == *U8 || other.type_id == *U8 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a * b)
        } else {
            Any::new(f64::NAN)
        }
    }
}

impl MulAssign for Any {
    fn mul_assign(&mut self, other: Self) {
        *self = self.clone() * other;
    }
}

#[cfg(test)]
mod test_mul_for_any {
    use super::*;

    #[test]
    fn test_mul() {
        struct TestCase {
            name: String,
            a: Any,
            b: Any,
            result: Any,
        }

        let test_cases = vec![
            TestCase {
                name: "i64".to_string(),
                a: Any::new(5_i64),
                b: Any::new(10_i64),
                result: Any::new(50_i64),
            },
            TestCase {
                name: "u64".to_string(),
                a: Any::new(5_u64),
                b: Any::new(10_u64),
                result: Any::new(50_i64),
            },
            TestCase {
                name: "f32".to_string(),
                a: Any::new(5.0_f32),
                b: Any::new(10.0_f32),
                result: Any::new(50.0_f64),
            },
            TestCase {
                name: "f64".to_string(),
                a: Any::new(5.0),
                b: Any::new(10.0),
                result: Any::new(50.0),
            },
        ];

        for test_case in test_cases {
            let result = test_case.a * test_case.b;
            assert_eq!(result, test_case.result, "TC: {}", test_case.name);
        }
    }

    #[test]
    fn test_mul_assign() {
        let mut a = Any::new(5_i64);
        let b = Any::new(10_i64);
        a *= b;
        assert_eq!(a, Any::new(50_i64));
    }
}

impl Div for Any {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else if self.type_id == other.type_id {
            match self.type_id {
                type_id if type_id == *I8 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *I16 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *I32 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *I64 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *ISIZE => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *U8 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *U16 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *U32 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *U64 => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *USIZE => {
                    let a = self.data.to_integer();
                    let b = other.data.to_integer();
                    Any::new(a / b)
                }
                type_id if type_id == *F32 => {
                    let a = self.data.to_float();
                    let b = other.data.to_float();
                    Any::new(a / b)
                }
                type_id if type_id == *F64 => {
                    let a = self.data.to_float();
                    let b = other.data.to_float();
                    Any::new(a / b)
                }
                _ => Any::new(f64::NAN),
            }
        } else if self.type_id == *STRING || other.type_id == *STRING {
            Any::new(f64::NAN)
        } else if self.type_id == *STR || other.type_id == *STR {
            Any::new(f64::NAN)
        } else if self.type_id == *F64 || other.type_id == *F64 {
            let a: f64 = self.data.to_float();
            let b = other.data.to_float();
            Any::new(a / b)
        } else if self.type_id == *F32 || other.type_id == *F32 {
            let a: f64 = self.data.to_float();
            let b = other.data.to_float();
            Any::new(a / b)
        } else if self.type_id == *I64 || other.type_id == *I64 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a / b)
        } else if self.type_id == *I32 || other.type_id == *I32 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a / b)
        } else if self.type_id == *I16 || other.type_id == *I16 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a / b)
        } else if self.type_id == *I8 || other.type_id == *I8 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            let result = a + b;
            Any::new(result)
        } else if self.type_id == *U64 || other.type_id == *U64 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a / b)
        } else if self.type_id == *U32 || other.type_id == *U32 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a / b)
        } else if self.type_id == *U16 || other.type_id == *U16 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a / b)
        } else if self.type_id == *U8 || other.type_id == *U8 {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a / b)
        } else {
            Any::new(f64::NAN)
        }
    }
}

impl DivAssign for Any {
    fn div_assign(&mut self, other: Self) {
        *self = self.clone() / other;
    }
}

#[cfg(test)]
mod test_div_for_any {
    use super::*;

    #[test]
    fn test_div() {
        struct TestCase {
            name: String,
            a: Any,
            b: Any,
            result: Any,
        }

        let test_cases = vec![
            TestCase {
                name: "i64".to_string(),
                a: Any::new(5_i64),
                b: Any::new(10_i64),
                result: Any::new(0_i64),
            },
            TestCase {
                name: "u64".to_string(),
                a: Any::new(5_u64),
                b: Any::new(10_u64),
                result: Any::new(0_i64),
            },
            TestCase {
                name: "f32".to_string(),
                a: Any::new(5.0_f32),
                b: Any::new(10.0_f32),
                result: Any::new(0.5_f64),
            },
            TestCase {
                name: "f64".to_string(),
                a: Any::new(5.0),
                b: Any::new(10.0),
                result: Any::new(0.5),
            },
        ];

        for test_case in test_cases {
            let result = test_case.a / test_case.b;
            assert_eq!(result, test_case.result, "TC: {}", test_case.name);
        }
    }

    #[test]
    fn test_div_assign() {
        let mut a = Any::new(5_i64);
        let b = Any::new(10_i64);
        a /= b;
        assert_eq!(a, Any::new(0_i64));
    }
}

impl Not for Any {
    type Output = Self;

    fn not(self) -> Self {
        if self.type_id == *NULL {
            Any::new(_null)
        } else {
            let a = self.data.to_boolean();
            Any::new(!a)
        }
    }
}

#[cfg(test)]
mod test_not_for_any {
    use super::*;

    #[test]
    fn test_not() {
        struct TestCase {
            name: String,
            a: Any,
            result: Any,
        }

        let test_cases = vec![
            TestCase {
                name: "true".to_string(),
                a: Any::new(true),
                result: Any::new(false),
            },
            TestCase {
                name: "false".to_string(),
                a: Any::new(false),
                result: Any::new(true),
            },
            TestCase {
                name: "zero value".to_string(),
                a: Any::new(0),
                result: Any::new(true),
            },
            TestCase {
                name: "non zero value".to_string(),
                a: Any::new(4444),
                result: Any::new(false),
            },
        ];

        for test_case in test_cases {
            let result = !test_case.a;
            assert_eq!(result, test_case.result, "TC: {}", test_case.name);
        }
    }
}

impl PartialEq for Any {
    fn eq(&self, other: &Self) -> bool {
        if self.type_id != other.type_id {
            false
        } else {
            match self.type_id {
                type_id if type_id == *I8 => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *I16 => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *I32 => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *I64 => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *ISIZE => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *U8 => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *U16 => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *U32 => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *U64 => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *USIZE => self.data.to_integer() == other.data.to_integer(),
                type_id if type_id == *F32 => self.data.to_float() == other.data.to_float(),
                type_id if type_id == *F64 => self.data.to_float() == other.data.to_float(),
                type_id if type_id == *STRING => self.data.to_string() == other.data.to_string(),
                type_id if type_id == *STR => self.data.to_string() == other.data.to_string(),
                type_id if type_id == *BOOL => self.data.to_boolean() == other.data.to_boolean(),
                type_id if type_id == *ARRAY => self.data.to_array() == other.data.to_array(),
                type_id if type_id == *MAP => self.data.to_map() == other.data.to_map(),
                type_id if type_id == *OBJECT => self
                    .data
                    .to_object_ref()
                    .ptr_eq(other.data.to_object_ref()),
                _ => self.data.to_string() == other.data.to_string(),
            }
        }
    }
}

impl Eq for Any {}

#[cfg(test)]
mod test_eq_for_any {
    use super::*;

    #[test]
    fn test_eq() {
        let a = Any::new(5);
        let b = Any::new(5);
        assert_eq!(a, b);

        let a = Any::new(5);
        let b = Any::new(10);
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::new(5.0);
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::new(5.0);
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::new("5");
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::new("5");
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::new(true);
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::new(false);
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::from(vec![1, 2, 3]);
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::from(HashMap::new());
        assert_ne!(a, b);

        let a = Any::new(5);
        let b = Any::new(_null);
        assert_ne!(a, b);
    }
}

impl Hash for Any {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.type_id.hash(state);
        match self.type_id {
            type_id if type_id == *I8 => self.data.to_integer().hash(state),
            type_id if type_id == *I16 => self.data.to_integer().hash(state),
            type_id if type_id == *I32 => self.data.to_integer().hash(state),
            type_id if type_id == *I64 => self.data.to_integer().hash(state),
            type_id if type_id == *ISIZE => self.data.to_integer().hash(state),
            type_id if type_id == *U8 => self.data.to_integer().hash(state),
            type_id if type_id == *U16 => self.data.to_integer().hash(state),
            type_id if type_id == *U32 => self.data.to_integer().hash(state),
            type_id if type_id == *U64 => self.data.to_integer().hash(state),
            type_id if type_id == *USIZE => self.data.to_integer().hash(state),
            type_id if type_id == *F32 => self.data.to_float().to_bits().hash(state),
            type_id if type_id == *F64 => self.data.to_float().to_bits().hash(state),
            type_id if type_id == *STRING => self.data.to_string().hash(state),
            type_id if type_id == *STR => self.data.to_string().hash(state),
            type_id if type_id == *BOOL => self.data.to_boolean().hash(state),
            type_id if type_id == *ARRAY => self.data.to_array().0.hash(state),
            type_id if type_id == *MAP => self.data.to_string().hash(state),
            type_id if type_id == *OBJECT => self.data.to_object_ref().as_ptr().hash(state),
            _ => self.data.to_string().hash(state),
        }
    }
}

impl<T> Index<T> for Any
where
    T: Into<Any>,
{
    type Output = Any;

    fn index(&self, index: T) -> &Self::Output {
        let key: Any = index.into();

        if self.type_id == *ARRAY {
            let array = self.data.to_array_ref();
            let key = key.data.to_integer() as usize;
            if key >= array.0.len() {
                return &null;
            }

            &array.0[key]
        } else if self.type_id == *MAP {
            let map = self.data.to_map_ref();

            map.0.get(&key).unwrap_or(&null)
        } else if self.type_id == *OBJECT {
            self.data
                .to_object_ref()
                .get_ref(&key.to_str())
                .unwrap_or(&null)
        } else {
            &null
        }
    }
}

impl<T> IndexMut<T> for Any
where
    T: Into<Any>,
{
    fn index_mut(&mut self, index: T) -> &mut Self::Output {
        let key: Any = index.into();

        if self.type_id == *ARRAY {
            let array = self.data.to_array_mut();
            let key = key.data.to_integer() as usize;
            if key >= array.0.len() {
                unsafe {
                    let uninit: std::mem::MaybeUninit<Self::Output> =
                        std::mem::MaybeUninit::uninit();
                    let ptr = uninit.as_ptr() as *mut Self::Output;
                    *ptr = null.clone();
                    return &mut *ptr;
                }
            }

            &mut array.0[key]
        } else if self.type_id == *MAP {
            let map = self.data.to_map_mut();

            if map.0.get(&key).is_none() {
                map.0.insert(key.clone(), null.clone());
            }

            map.0.get_mut(&key).unwrap()
        } else if self.type_id == *OBJECT {
            self.data.to_object_ref().get_own_mut_or_insert(key.to_str())
        } else {
            unsafe {
                let uninit: std::mem::MaybeUninit<Self::Output> = std::mem::MaybeUninit::uninit();
                let ptr = uninit.as_ptr() as *mut Self::Output;
                *ptr = null.clone();
                &mut *ptr
            }
        }
    }
}

#[cfg(test)]
mod test_indexer_for_any {
    use super::*;

    #[test]
    fn test_array_indexer() {
        let a = Any::from(vec![1, 2, 3]);
        assert_eq!(a[0], Any::new(1));
        assert_eq!(a[1], Any::new(2));
        assert_eq!(a[2], Any::new(3));
        assert_eq!(a[3], Any::new(_null));
    }

    #[test]
    fn test_map_indexer() {
        let mut a = Any::from(HashMap::new());
        a[Any::from(1)] = Any::new(1);
        a[Any::from(2)] = Any::new(2);
        a[3] = Any::new(3);
        assert_eq!(a[Any::from(1)], Any::new(1));
        assert_eq!(a[Any::from(2)], Any::new(2));
        assert_eq!(a[Any::from(3)], Any::new(3));
        assert_eq!(a[Any::from(4)], Any::new(_null));
    }
}

impl IntoIterator for Any {
    type Item = Any;
    type IntoIter = AnyIterator;

    fn into_iter(self) -> Self::IntoIter {
        if self.type_id == *ARRAY {
            let array = self.data.to_array();
            Box::new(array.0.into_iter())
        } else if self.type_id == *MAP {
            let map = self.data.to_map();
            Box::new(map.0.into_iter().map(|(k, v)| Any::from(Pair::new(k, v))))
        } else if self.type_id == *OBJECT {
            let entries = self.data.to_object_ref().own_entries();
            Box::new(
                entries
                    .into_iter()
                    .map(|(k, v)| Any::from(Pair::new(k, v))),
            )
        } else if self.type_id == *STRING || self.type_id == *STR {
            let iter = self
                .data
                .to_string()
                .chars()
                .map(Any::from)
                .collect::<Vec<_>>()
                .into_iter();
            Box::new(iter)
        } else {
            panic!("Cannot iterate over non-iterable type");
        }
    }
}

type AnyIterator = Box<dyn Iterator<Item = Any>>;

impl IntoIterator for Array {
    type Item = Any;
    type IntoIter = AnyIterator;

    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.0.into_iter())
    }
}

type AnyPairIterator = Box<dyn Iterator<Item = (Any, Any)>>;

impl IntoIterator for Map {
    type Item = (Any, Any);
    type IntoIter = AnyPairIterator;

    fn into_iter(self) -> Self::IntoIter {
        (Box::new(self.0.into_iter())) as _
    }
}

impl Shr for Any {
    type Output = Any;

    fn shr(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else if self.type_id == *FUNCTION && other.type_id == *FUNCTION {
            let a = self.to_function();
            let b = other.to_function();
            Any::from(a.composite(b))
        } else {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a >> b)
        }
    }
}

impl ShrAssign for Any {
    fn shr_assign(&mut self, other: Self) {
        *self = self.clone() >> other;
    }
}

#[cfg(test)]
mod test_shr_for_any {
    use super::*;

    #[test]
    fn test_shr() {
        let a = Any::new(8);
        let b = Any::new(2);
        assert_eq!(a >> b, Any::new(2_i64));

        let a = Any::new(8);
        let b = Any::new(3);
        assert_eq!(a >> b, Any::new(1_i64));

        let a = Any::new(8);
        let b = Any::new(4);
        assert_eq!(a >> b, Any::new(0_i64));
    }

    #[test]
    fn test_shr_assign() {
        let mut a = Any::new(8);
        let b = Any::new(2);
        a >>= b;
        assert_eq!(a, Any::new(2_i64));
    }
}

impl Shl for Any {
    type Output = Any;

    fn shl(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a << b)
        }
    }
}

impl ShlAssign for Any {
    fn shl_assign(&mut self, other: Self) {
        *self = self.clone() << other;
    }
}

#[cfg(test)]
mod test_shl_for_any {
    use super::*;

    #[test]
    fn test_shl() {
        let a = Any::new(1);
        let b = Any::new(2);
        assert_eq!(a << b, Any::new(4_i64));

        let a = Any::new(1);
        let b = Any::new(3);
        assert_eq!(a << b, Any::new(8_i64));

        let a = Any::new(1);
        let b = Any::new(4);
        assert_eq!(a << b, Any::new(16_i64));
    }

    #[test]
    fn test_shl_assign() {
        let mut a = Any::new(1);
        let b = Any::new(2);
        a <<= b;
        assert_eq!(a, Any::new(4_i64));
    }
}

impl BitAnd for Any {
    type Output = Any;

    fn bitand(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a & b)
        }
    }
}

impl BitAndAssign for Any {
    fn bitand_assign(&mut self, other: Self) {
        *self = self.clone() & other;
    }
}

#[cfg(test)]
mod test_bit_and_for_any {
    use super::*;

    #[test]
    fn test_bit_and() {
        let a = Any::new(12);
        let b = Any::new(10);
        assert_eq!(a & b, Any::new(8_i64));

        let a = Any::new(5);
        let b = Any::new(3);
        assert_eq!(a & b, Any::new(1_i64));

        let a = Any::new(7);
        let b = Any::new(0);
        assert_eq!(a & b, Any::new(0_i64));

        let a = Any::new(true);
        let b = Any::new(1);
        assert_eq!(a & b, Any::new(1_i64 & 1_i64));

        let a = Any::new(1);
        assert_eq!(a & Any::from(_null), Any::new(_null));
    }

    #[test]
    fn test_bit_and_assign() {
        let mut a = Any::new(12);
        let b = Any::new(10);
        a &= b;
        assert_eq!(a, Any::new(8_i64));
    }
}

impl BitOr for Any {
    type Output = Any;

    fn bitor(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a | b)
        }
    }
}

impl BitOrAssign for Any {
    fn bitor_assign(&mut self, other: Self) {
        *self = self.clone() | other;
    }
}

#[cfg(test)]
mod test_bit_or_for_any {
    use super::*;

    #[test]
    fn test_bit_or() {
        let a = Any::new(12);
        let b = Any::new(10);
        assert_eq!(a | b, Any::new(14_i64));

        let a = Any::new(5);
        let b = Any::new(3);
        assert_eq!(a | b, Any::new(7_i64));

        let a = Any::new(7);
        let b = Any::new(0);
        assert_eq!(a | b, Any::new(7_i64));

        let a = Any::new(true);
        let b = Any::new(1);
        assert_eq!(a | b, Any::new(1_i64 | 1_i64));

        let a = Any::new(1);
        assert_eq!(a | Any::from(_null), Any::new(_null));
    }

    #[test]
    fn test_bit_or_assign() {
        let mut a = Any::new(12);
        let b = Any::new(10);
        a |= b;
        assert_eq!(a, Any::new(14_i64));
    }
}

impl BitXor for Any {
    type Output = Any;

    fn bitxor(self, other: Self) -> Self {
        if self.type_id == *NULL || other.type_id == *NULL {
            Any::new(_null)
        } else {
            let a = self.data.to_integer();
            let b = other.data.to_integer();
            Any::new(a ^ b)
        }
    }
}

impl BitXorAssign for Any {
    fn bitxor_assign(&mut self, other: Self) {
        *self = self.clone() ^ other;
    }
}

#[cfg(test)]
mod test_bit_xor_for_any {
    use super::*;

    #[test]
    fn test_bit_xor() {
        let a = Any::new(12);
        let b = Any::new(10);
        assert_eq!(a ^ b, Any::new(6_i64));

        let a = Any::new(5);
        let b = Any::new(3);
        assert_eq!(a ^ b, Any::new(6_i64));

        let a = Any::new(7);
        let b = Any::new(7);
        assert_eq!(a ^ b, Any::new(0_i64));

        let a = Any::new(true);
        let b = Any::new(1);
        assert_eq!(a ^ b, Any::new(1_i64 ^ 1_i64));

        let a = Any::new(1);
        assert_eq!(a ^ Any::from(_null), Any::new(_null));
    }

    #[test]
    fn test_bit_xor_assign() {
        let mut a = Any::new(12);
        let b = Any::new(10);
        a ^= b;
        assert_eq!(a, Any::new(6_i64));
    }
}

/// Create a new array
///
/// Usage is similar to the `vec!` macro.
/// Each element is auto-boxed as any, and the final return value is also any.
/**
 ```rust
use anyrust::*;
let mut arr = array![1, 2, 3, 4, 5];
arr.push(4444);
arr.push("foo");

for e in arr {
    println!("{e}");
}
 ```
 */
#[macro_export]
macro_rules! array {
    ($($x:expr),*) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push(Any::from($x));
            )*

            Any::from(anyrust::Array::from(temp_vec))
        }
    };
}

/// Create a new params array (same as array! macro)
///
pub use array as params;

/// Create a new function
///
/// This provides a shortcut to creating a Function object via macro expansion.
/**
```rust
use anyrust::*;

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
 */
#[macro_export]
macro_rules! function {
    ($($arg:ident),* => $body:block) => {
        {
            // for args_count
            let mut n = 0;

            $(
                #[allow(unused_variables)]
                let $arg = 0;
                n += 1;
            )*

            anyrust::Any::from(anyrust::Function::new(move |args| {
                let mut arg_index = 0;
                $(
                    let $arg = args[arg_index].clone();
                    arg_index += 1;
                )*
                $body
            }, n))
        }
    };
}

/// Create a new pair
///
/// This provides a shortcut to creating a Pair object via macro expansion.
/**
```rust
use anyrust::*;

let pair = pair!(1, 2);
assert_eq!(Any::from(Pair::new(1,2)), pair);
```
*/
#[macro_export]
macro_rules! pair {
    ($key:expr, $value:expr) => {{
        anyrust::Any::from(anyrust::Pair::new(
            anyrust::Any::from($key),
            anyrust::Any::from($value),
        ))
    }};
}

/// Create a new map
///
/// This provides a shortcut to creating a Map object via macro expansion.
/**
```rust
use anyrust::*;

let map = map!{
    "foo" => 1,
    "bar" => 2,
    "baz" => 3,
};

let result = map[any("foo")].clone();
assert_eq!(result, Any::from(1));
```
*/
#[macro_export]
macro_rules! map {
    ($($key:expr => $value:expr),* $(,)?) => {
        {
            let mut temp_map = std::collections::HashMap::new();
            $(
                temp_map.insert(anyrust::Any::from($key), anyrust::Any::from($value));
            )*

            anyrust::Any::from(anyrust::Map::from(temp_map))
        }
    };
}

/// Create a new object
///
/// Properties can be written as `key: value` (identifier key) or `key => value` (expression key).
/// Keys are converted to strings, and the final return value is any.
/**
```rust
use anyrust::*;

let mut person = object!{
    name: "John",
    age: 20,
};
person["greet"] = function!(name => { any("hello, ") + name });

let config = object!{ "max-size" => 100, 1 => "one" };

assert_eq!(person["name"], any("John"));
assert_eq!(config[1], any("one"));
```
*/
#[macro_export]
macro_rules! object {
    ($($key:ident : $value:expr),* $(,)?) => {
        {
            let temp_object = anyrust::Object::new();
            $(
                temp_object.set(stringify!($key), anyrust::Any::from($value));
            )*

            anyrust::Any::from(temp_object)
        }
    };
    ($($key:expr => $value:expr),* $(,)?) => {
        {
            let temp_object = anyrust::Object::new();
            $(
                temp_object.set(anyrust::Any::from($key), anyrust::Any::from($value));
            )*

            anyrust::Any::from(temp_object)
        }
    };
}

/// Create a new method
///
/// Same as `function!`, but the first identifier is bound to `this`,
/// which is the object the method is invoked on. (See [`Any::invoke`])
/// `this` is null when called with `call`.
/**
```rust
use anyrust::*;

let mut person = object!{ name: "John" };
person["greet"] = method!(this, greeting => {
    greeting + any(", ") + this["name"].clone()
});

assert_eq!(person.invoke("greet", params!["hello"]), any("hello, John"));
```
*/
#[macro_export]
macro_rules! method {
    ($this:ident $(, $arg:ident)* => $body:block) => {
        {
            // for args_count
            #[allow(unused_mut)]
            let mut n = 0;

            $(
                #[allow(unused_variables)]
                let $arg = 0;
                n += 1;
            )*

            anyrust::Any::from(anyrust::Function::new_method(move |this, args| {
                let _ = &args;
                #[allow(unused_mut, unused_variables)]
                let mut $this = this;
                #[allow(unused_mut)]
                let mut arg_index = 0;
                $(
                    #[allow(unused_mut)]
                    let mut $arg = args[arg_index].clone();
                    arg_index += 1;
                )*
                let _ = arg_index;
                $body
            }, n))
        }
    };
}
