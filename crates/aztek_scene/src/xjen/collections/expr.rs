//! The expressions collection attributes are written in: a small expression language with `$variables`,
//! assignments ended by `;`, `#` comments, numbers, `[x, y, z]` vectors, arithmetic, comparisons, `? :`, and calls
//! (`map`, `rand` and the usual maths). The value of the last expression is the attribute's. Vectors work
//! component-wise; a vector where a number is wanted gives its first component. Written for Aztek from the language's
//! public description.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Num(f64),
    Vec([f64; 3]),
}

impl Value {
    pub fn num(self) -> f64 {
        match self {
            Value::Num(x) => x,
            Value::Vec(v) => v[0],
        }
    }
    pub fn vec(self) -> [f64; 3] {
        match self {
            Value::Num(x) => [x; 3],
            Value::Vec(v) => v,
        }
    }
    fn zip(a: Value, b: Value, f: impl Fn(f64, f64) -> f64) -> Value {
        match (a, b) {
            (Value::Num(x), Value::Num(y)) => Value::Num(f(x, y)),
            _ => {
                let (x, y) = (a.vec(), b.vec());
                Value::Vec([f(x[0], y[0]), f(x[1], y[1]), f(x[2], y[2])])
            }
        }
    }
}

/// What an expression asks of the primitive it is evaluated for.
pub trait Context {
    /// The next number of the primitive's own random sequence, in [0, 1).
    fn rand(&mut self) -> f64;
    /// A map's value at the primitive's root: the map folder as written, and the channel when one is asked for.
    fn map(&mut self, path: &str, channel: Option<usize>) -> Value;
    /// A built-in variable (`$cLength`, `$cWidth`, `$u`, `$v`, `$faceId`), if the context has it.
    fn var(&self, name: &str) -> Option<Value>;
}

#[derive(Clone, Debug)]
enum Node {
    Num(f64),
    Str(String),
    Var(String),
    Vec(Box<[Node; 3]>),
    Neg(Box<Node>),
    Not(Box<Node>),
    Bin(char2, Box<Node>, Box<Node>),
    Cond(Box<Node>, Box<Node>, Box<Node>),
    Call(String, Vec<Node>),
}

/// Two-character operator names packed in a u16 for matching (`<=`, `&&`), single ones as themselves.
#[allow(non_camel_case_types)]
type char2 = u16;

const fn op(a: u8, b: u8) -> char2 {
    ((a as u16) << 8) | b as u16
}

#[derive(Clone, Debug)]
pub struct Expr {
    assigns: Vec<(String, Node)>,
    result: Option<Node>,
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Var(String),
    Ident(String),
    Op(char2),
}

fn lex(src: &str) -> Vec<Tok> {
    let b: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '#' {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c.is_ascii_digit() || (c == '.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let s = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == '.') {
                i += 1;
            }
            if i < b.len() && (b[i] == 'e' || b[i] == 'E') {
                let mut j = i + 1;
                if j < b.len() && (b[j] == '+' || b[j] == '-') {
                    j += 1;
                }
                if j < b.len() && b[j].is_ascii_digit() {
                    i = j;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            out.push(Tok::Num(b[s..i].iter().collect::<String>().parse().unwrap_or(0.0)));
        } else if c == '$' {
            let s = i + 1;
            i += 1;
            while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            out.push(Tok::Var(b[s..i].iter().collect()));
        } else if c.is_alphabetic() || c == '_' {
            let s = i;
            while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            out.push(Tok::Ident(b[s..i].iter().collect()));
        } else if c == '\'' || c == '"' {
            let s = i + 1;
            i += 1;
            while i < b.len() && b[i] != c {
                i += 1;
            }
            out.push(Tok::Str(b[s..i.min(b.len())].iter().collect()));
            i += 1;
        } else {
            let two = b.get(i + 1).copied().unwrap_or(' ');
            let pair = matches!((c, two), ('<', '=') | ('>', '=') | ('=', '=') | ('!', '=') | ('&', '&') | ('|', '|'));
            if pair {
                out.push(Tok::Op(op(c as u8, two as u8)));
                i += 2;
            } else {
                out.push(Tok::Op(c as u16));
                i += 1;
            }
        }
    }
    out
}

struct Parser {
    t: Vec<Tok>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn is_op(&self, o: char2) -> bool {
        self.peek() == Some(&Tok::Op(o))
    }
    fn eat(&mut self, o: char2) -> bool {
        if self.is_op(o) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expr(&mut self) -> Node {
        let c = self.or();
        if self.eat(b'?' as u16) {
            let a = self.expr();
            self.eat(b':' as u16);
            let b = self.expr();
            return Node::Cond(Box::new(c), Box::new(a), Box::new(b));
        }
        c
    }
    fn binary(&mut self, ops: &[char2], next: fn(&mut Self) -> Node) -> Node {
        let mut l = next(self);
        loop {
            let Some(&o) = ops.iter().find(|&&o| self.is_op(o)) else { return l };
            self.i += 1;
            let r = next(self);
            l = Node::Bin(o, Box::new(l), Box::new(r));
        }
    }
    fn or(&mut self) -> Node {
        self.binary(&[op(b'|', b'|')], Self::and)
    }
    fn and(&mut self) -> Node {
        self.binary(&[op(b'&', b'&')], Self::cmp)
    }
    fn cmp(&mut self) -> Node {
        self.binary(&[op(b'=', b'='), op(b'!', b'='), op(b'<', b'='), op(b'>', b'='), b'<' as u16, b'>' as u16], Self::add)
    }
    fn add(&mut self) -> Node {
        self.binary(&[b'+' as u16, b'-' as u16], Self::mul)
    }
    fn mul(&mut self) -> Node {
        self.binary(&[b'*' as u16, b'/' as u16, b'%' as u16], Self::unary)
    }
    fn unary(&mut self) -> Node {
        if self.eat(b'-' as u16) {
            return Node::Neg(Box::new(self.unary()));
        }
        if self.eat(b'+' as u16) {
            return self.unary();
        }
        if self.eat(b'!' as u16) {
            return Node::Not(Box::new(self.unary()));
        }
        let base = self.atom();
        if self.eat(b'^' as u16) {
            let e = self.unary();
            return Node::Bin(b'^' as u16, Box::new(base), Box::new(e));
        }
        base
    }
    fn atom(&mut self) -> Node {
        match self.t.get(self.i).cloned() {
            Some(Tok::Num(x)) => {
                self.i += 1;
                Node::Num(x)
            }
            Some(Tok::Str(s)) => {
                self.i += 1;
                Node::Str(s)
            }
            Some(Tok::Var(v)) => {
                self.i += 1;
                Node::Var(v)
            }
            Some(Tok::Ident(name)) => {
                self.i += 1;
                let mut args = Vec::new();
                if self.eat(b'(' as u16) {
                    if !self.eat(b')' as u16) {
                        loop {
                            args.push(self.expr());
                            if self.eat(b',' as u16) {
                                continue;
                            }
                            self.eat(b')' as u16);
                            break;
                        }
                    }
                }
                Node::Call(name, args)
            }
            Some(Tok::Op(o)) if o == b'(' as u16 => {
                self.i += 1;
                let e = self.expr();
                self.eat(b')' as u16);
                e
            }
            Some(Tok::Op(o)) if o == b'[' as u16 => {
                self.i += 1;
                let a = self.expr();
                self.eat(b',' as u16);
                let b = self.expr();
                self.eat(b',' as u16);
                let c = self.expr();
                self.eat(b']' as u16);
                Node::Vec(Box::new([a, b, c]))
            }
            _ => {
                self.i += 1;
                Node::Num(0.0)
            }
        }
    }
}

impl Expr {
    /// Reads an attribute's text; the file writes line breaks as `\n`.
    pub fn parse(src: &str) -> Expr {
        let text = src.replace("\\n", "\n");
        let mut p = Parser { t: lex(&text), i: 0 };
        let mut assigns = Vec::new();
        let mut result = None;
        while p.peek().is_some() {
            // `$name = value;`
            if let (Some(Tok::Var(v)), Some(Tok::Op(o))) = (p.t.get(p.i).cloned(), p.t.get(p.i + 1).cloned()) {
                if o == b'=' as u16 {
                    p.i += 2;
                    let e = p.expr();
                    p.eat(b';' as u16);
                    assigns.push((v, e));
                    continue;
                }
            }
            if p.eat(b';' as u16) {
                continue;
            }
            let start = p.i;
            result = Some(p.expr());
            p.eat(b';' as u16);
            if p.i == start {
                p.i += 1;
            }
        }
        Expr { assigns, result }
    }

    /// A plain number with no variables or calls: its value, so a constant need not be evaluated per primitive.
    pub fn constant(&self) -> Option<Value> {
        fn konst(n: &Node, vars: &HashMap<String, Value>) -> Option<Value> {
            Some(match n {
                Node::Num(x) => Value::Num(*x),
                Node::Var(v) => *vars.get(v)?,
                Node::Neg(a) => Value::zip(Value::Num(0.0), konst(a, vars)?, |x, y| x - y),
                Node::Vec(v) => Value::Vec([konst(&v[0], vars)?.num(), konst(&v[1], vars)?.num(), konst(&v[2], vars)?.num()]),
                Node::Bin(o, a, b) if [b'+' as u16, b'-' as u16, b'*' as u16, b'/' as u16].contains(o) => {
                    arith(*o, konst(a, vars)?, konst(b, vars)?)
                }
                _ => return None,
            })
        }
        let mut vars = HashMap::new();
        for (k, e) in &self.assigns {
            vars.insert(k.clone(), konst(e, &vars)?);
        }
        konst(self.result.as_ref()?, &vars)
    }

    pub fn eval(&self, cx: &mut dyn Context) -> Value {
        let mut vars: HashMap<String, Value> = HashMap::new();
        for (k, e) in &self.assigns {
            let v = eval(e, cx, &vars);
            vars.insert(k.clone(), v);
        }
        self.result.as_ref().map_or(Value::Num(0.0), |r| eval(r, cx, &vars))
    }

    /// The maps the expression reads, as written.
    pub fn maps(&self) -> Vec<String> {
        fn walk(n: &Node, out: &mut Vec<String>) {
            match n {
                Node::Call(name, args) => {
                    if name == "map" {
                        if let Some(Node::Str(s)) = args.first() {
                            out.push(s.clone());
                        }
                    }
                    args.iter().for_each(|a| walk(a, out));
                }
                Node::Vec(v) => v.iter().for_each(|a| walk(a, out)),
                Node::Neg(a) | Node::Not(a) => walk(a, out),
                Node::Bin(_, a, b) => {
                    walk(a, out);
                    walk(b, out)
                }
                Node::Cond(a, b, c) => {
                    walk(a, out);
                    walk(b, out);
                    walk(c, out)
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for (_, e) in &self.assigns {
            walk(e, &mut out);
        }
        if let Some(r) = &self.result {
            walk(r, &mut out);
        }
        out
    }
}

fn arith(o: char2, a: Value, b: Value) -> Value {
    match o as u8 {
        b'+' => Value::zip(a, b, |x, y| x + y),
        b'-' => Value::zip(a, b, |x, y| x - y),
        b'*' => Value::zip(a, b, |x, y| x * y),
        b'/' => Value::zip(a, b, |x, y| if y == 0.0 { 0.0 } else { x / y }),
        b'%' => Value::zip(a, b, |x, y| if y == 0.0 { 0.0 } else { x.rem_euclid(y) }),
        b'^' => Value::zip(a, b, f64::powf),
        _ => Value::Num(0.0),
    }
}

fn truth(b: bool) -> Value {
    Value::Num(if b { 1.0 } else { 0.0 })
}

fn eval(n: &Node, cx: &mut dyn Context, vars: &HashMap<String, Value>) -> Value {
    match n {
        Node::Num(x) => Value::Num(*x),
        Node::Str(_) => Value::Num(0.0),
        Node::Var(v) => vars.get(v).copied().or_else(|| cx.var(v)).unwrap_or(Value::Num(0.0)),
        Node::Vec(v) => Value::Vec([eval(&v[0], cx, vars).num(), eval(&v[1], cx, vars).num(), eval(&v[2], cx, vars).num()]),
        Node::Neg(a) => Value::zip(Value::Num(0.0), eval(a, cx, vars), |x, y| x - y),
        Node::Not(a) => truth(eval(a, cx, vars).num() == 0.0),
        Node::Cond(c, a, b) => {
            if eval(c, cx, vars).num() != 0.0 {
                eval(a, cx, vars)
            } else {
                eval(b, cx, vars)
            }
        }
        Node::Bin(o, a, b) => {
            let (x, y) = (eval(a, cx, vars), eval(b, cx, vars));
            match *o {
                o if o == op(b'|', b'|') => truth(x.num() != 0.0 || y.num() != 0.0),
                o if o == op(b'&', b'&') => truth(x.num() != 0.0 && y.num() != 0.0),
                o if o == op(b'=', b'=') => truth(x.num() == y.num()),
                o if o == op(b'!', b'=') => truth(x.num() != y.num()),
                o if o == op(b'<', b'=') => truth(x.num() <= y.num()),
                o if o == op(b'>', b'=') => truth(x.num() >= y.num()),
                o if o == b'<' as u16 => truth(x.num() < y.num()),
                o if o == b'>' as u16 => truth(x.num() > y.num()),
                o => arith(o, x, y),
            }
        }
        Node::Call(name, args) => call(name, args, cx, vars),
    }
}

fn call(name: &str, args: &[Node], cx: &mut dyn Context, vars: &HashMap<String, Value>) -> Value {
    if name == "map" {
        let path = match args.first() {
            Some(Node::Str(s)) => s.clone(),
            _ => return Value::Num(0.0),
        };
        let channel = args.get(1).map(|a| eval(a, cx, vars).num().max(0.0) as usize);
        return cx.map(&path, channel);
    }
    let a: Vec<Value> = args.iter().map(|x| eval(x, cx, vars)).collect();
    let n = |i: usize| a.get(i).map_or(0.0, |v| v.num());
    match name {
        "rand" => {
            let r = cx.rand();
            match a.len() {
                0 => Value::Num(r),
                1 => Value::Num(r * n(0)),
                _ => Value::Num(n(0) + (n(1) - n(0)) * r),
            }
        }
        "abs" => Value::zip(a.first().copied().unwrap_or(Value::Num(0.0)), Value::Num(0.0), |x, _| x.abs()),
        "min" => Value::zip(a.first().copied().unwrap_or(Value::Num(0.0)), a.get(1).copied().unwrap_or(Value::Num(0.0)), f64::min),
        "max" => Value::zip(a.first().copied().unwrap_or(Value::Num(0.0)), a.get(1).copied().unwrap_or(Value::Num(0.0)), f64::max),
        "clamp" => Value::Num(n(0).clamp(n(1).min(n(2)), n(2).max(n(1)))),
        "floor" => Value::Num(n(0).floor()),
        "ceil" => Value::Num(n(0).ceil()),
        "round" => Value::Num(n(0).round()),
        "sqrt" => Value::Num(n(0).max(0.0).sqrt()),
        "pow" => Value::Num(n(0).powf(n(1))),
        "exp" => Value::Num(n(0).exp()),
        "log" => Value::Num(n(0).max(1e-30).ln()),
        "sin" => Value::Num(n(0).sin()),
        "cos" => Value::Num(n(0).cos()),
        "tan" => Value::Num(n(0).tan()),
        "sind" => Value::Num(n(0).to_radians().sin()),
        "cosd" => Value::Num(n(0).to_radians().cos()),
        "lerp" | "mix" => Value::zip(a.first().copied().unwrap_or(Value::Num(0.0)), a.get(1).copied().unwrap_or(Value::Num(0.0)), |x, y| x + (y - x) * n(2)),
        "smoothstep" => {
            let t = ((n(0) - n(1)) / (n(2) - n(1)).max(1e-12)).clamp(0.0, 1.0);
            Value::Num(t * t * (3.0 - 2.0 * t))
        }
        "fit" => {
            let t = (n(0) - n(1)) / (n(2) - n(1)).max(1e-12);
            Value::Num(n(3) + t * (n(4) - n(3)))
        }
        _ => Value::Num(0.0),
    }
}

/// A ramp as the collection files write it, `rampUI(position,value,interpolation:...)`, read at a position.
#[derive(Clone, Debug, Default)]
pub struct Ramp {
    points: Vec<(f64, f64, i32)>,
}

impl Ramp {
    pub fn parse(text: &str) -> Option<Ramp> {
        let inner = text.trim().strip_prefix("rampUI(")?.strip_suffix(')')?;
        let mut points: Vec<(f64, f64, i32)> = inner
            .split(':')
            .filter_map(|p| {
                let v: Vec<f64> = p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (v.len() >= 2).then(|| (v[0], v[1], v.get(2).copied().unwrap_or(1.0) as i32))
            })
            .collect();
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        (!points.is_empty()).then_some(Ramp { points })
    }
    pub fn constant(v: f64) -> Ramp {
        Ramp { points: vec![(0.0, v, 1)] }
    }
    pub fn at(&self, t: f64) -> f64 {
        let p = &self.points;
        if p.is_empty() {
            return 0.0;
        }
        if t <= p[0].0 {
            return p[0].1;
        }
        for w in p.windows(2) {
            let (a, b) = (w[0], w[1]);
            if t <= b.0 {
                let s = if b.0 > a.0 { (t - a.0) / (b.0 - a.0) } else { 1.0 };
                // 0 none (step), 1 linear, 2 smooth, 3 spline: the curved kinds ease in and out.
                let s = match a.2 {
                    0 => 0.0,
                    1 => s,
                    _ => s * s * (3.0 - 2.0 * s),
                };
                return a.1 + (b.1 - a.1) * s;
            }
        }
        p[p.len() - 1].1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Cx {
        r: f64,
    }
    impl Context for Cx {
        fn rand(&mut self) -> f64 {
            self.r
        }
        fn map(&mut self, path: &str, channel: Option<usize>) -> Value {
            match (path, channel) {
                ("${DESC}/groom/length/", None) => Value::Num(0.4),
                ("${DESC}/groom/orient/", Some(c)) => Value::Num(c as f64 + 0.5),
                _ => Value::Vec([0.1, 0.2, 0.3]),
            }
        }
        fn var(&self, name: &str) -> Option<Value> {
            (name == "cLength").then_some(Value::Num(2.0))
        }
    }

    fn run(src: &str, r: f64) -> Value {
        Expr::parse(src).eval(&mut Cx { r })
    }

    #[test]
    fn reads_what_the_files_write() {
        assert_eq!(run("$a=0.3150;#0.0,1.0\\n$a", 0.0), Value::Num(0.315));
        assert_eq!(run("$a=0.7500;#-1.0,1.0\\n$a * $cLength", 0.0), Value::Num(1.5));
        assert_eq!(run("$WidthMin = 0.0200; #0.00,10.00\\n$WidthMax = 0.0250; #0.00,10.00\\nrand($WidthMin,$WidthMax)\\n", 0.5), Value::Num(0.0225));
        assert_eq!(run("map('${DESC}/groom/length/')*1", 0.0), Value::Num(0.4));
        assert_eq!(run("map('${DESC}/groom/orient/',1)", 0.0), Value::Num(1.5));
        assert_eq!(run("$percentStray =4; #0,100\\n$a=rand() < $percentStray/100.0 ? 1 : 0;\\n$a", 0.01), Value::Num(1.0));
        assert_eq!(run("$percentStray =4; #0,100\\n$a=rand() < $percentStray/100.0 ? 1 : 0;\\n$a", 0.5), Value::Num(0.0));
        assert_eq!(run("$a=[1.0,0.4313725,0.0];#color\\n$a", 0.0), Value::Vec([1.0, 0.4313725, 0.0]));
        assert_eq!(run("$a=map('${DESC}/paintmaps/offset_map');#3dpaint,50.0\\n$a *0.16 - 0.04\\n\\n", 0.0).num(), 0.1 * 0.16 - 0.04);
        assert_eq!(run("1.0 # map('${DESC}/density/')", 0.0), Value::Num(1.0));
        assert_eq!(run(".2 * $cLength", 0.0).num(), 0.4);
        assert_eq!(run("-2^2", 0.0).num(), -4.0);
        assert_eq!(Expr::parse("$a=0.0400;#0.005,0.5\\n$a").constant(), Some(Value::Num(0.04)));
        assert_eq!(Expr::parse("rand(0.0,0.5) * $cLength").constant(), None);
        assert_eq!(Expr::parse("map('${DESC}/groom/bend/',0)").maps(), vec!["${DESC}/groom/bend/".to_string()]);
    }

    #[test]
    fn ramps() {
        let r = Ramp::parse("rampUI(0.0,0.0,1:1.0,1.0,1)").unwrap();
        assert_eq!(r.at(0.25), 0.25);
        let r = Ramp::parse("rampUI(0.0,0.0,3:0.5,1.0,3:1.0,0.0,3)").unwrap();
        assert_eq!(r.at(0.5), 1.0);
        assert_eq!(r.at(1.0), 0.0);
        assert_eq!(Ramp::parse("rampUI(0.0,0.5,3)").unwrap().at(0.7), 0.5);
    }
}
