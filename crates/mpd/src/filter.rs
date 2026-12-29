pub struct Filter<'a> {
    pub option: FilterOption,
    pub operator: Operator,
    pub value: &'a str,
}

pub enum FilterOption {
    Tag,
    File,
    Base,
}

pub enum Operator {
    Contains,
    StartsWith,
    Equal,
    Not,
}

impl<'a> Filter<'a> {
    pub fn str(&self) -> &str {
        let operator = match self.operator {
            Operator::Contains => "contains",
            Operator::StartsWith => "starts-with",
            Operator::Equal => "==",
            Operator::Not => "!=",
        };

        let str = format!("r");

        str.as_str()
    }
}
