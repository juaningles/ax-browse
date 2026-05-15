use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub i64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AxValue {
    Text(String),
    Number(f64),
    Bool(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_id_equality() {
        assert_eq!(NodeId(1), NodeId(1));
        assert_ne!(NodeId(1), NodeId(2));
    }

    #[test]
    fn rect_center() {
        let r = Rect { x: 10.0, y: 20.0, width: 100.0, height: 50.0 };
        assert_eq!(r.center(), (60.0, 45.0));
    }

    #[test]
    fn ax_value_serde_roundtrip() {
        let values = vec![
            AxValue::Text("hello".into()),
            AxValue::Number(3.14),
            AxValue::Bool(true),
        ];
        for v in &values {
            let json = serde_json::to_string(v).unwrap();
            let back: AxValue = serde_json::from_str(&json).unwrap();
            assert_eq!(&back, v);
        }
    }
}
