#![allow(non_upper_case_globals)]
#![allow(clippy::vec_init_then_push)]
#![allow(clippy::if_same_then_else)]

use std::{
    any::TypeId,
    borrow::BorrowMut,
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
    f: Rc<dyn Fn(Any) -> Any>,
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
    pub fn new(f: impl Fn(Any) -> Any + 'static + Send + Sync, args_count: usize) -> Self {
        Self {
            f: Rc::new(f),
            args_count,
        }
    }

    pub fn call(&self, args: Any) -> Any {
        let mut rc = self.f.clone();
        let borrowed = rc.borrow_mut();

        borrowed(args)
    }

    pub fn composite(&self, other: Self) -> Self {
        use crate as anyrust;

        let f = self.f.clone();
        let other_f = other.f.clone();
        let args_count = self.args_count;

        Self {
            f: Rc::new(move |args| {
                let result = f(args.clone());
                other_f(params![result])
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
    ToInteger + ToFloat + ToArray + ToMap + ToBoolean + ToStr + ToPair + ToFunction
{
}

impl<T: ToInteger + ToFloat + ToArray + ToMap + ToBoolean + ToStr + ToPair + ToFunction> AutoCast
    for T
{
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
        } else {
            Any::from(_null)
        }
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

/// value of Null type
pub static null: LazyLock<Any> = LazyLock::new(|| Any::new(_null));
static EMPTY_ARRAY: LazyLock<Array> = LazyLock::new(|| Array(vec![]));
static EMPTY_MAP: LazyLock<Map> = LazyLock::new(|| Map(HashMap::new()));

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
