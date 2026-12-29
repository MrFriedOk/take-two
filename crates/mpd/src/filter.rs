use crate::tag::Tag;

pub struct Filter<'a> {
    pub option: FilterOption,
    pub operator: Operator,
    pub value: &'a str,
}

pub enum FilterOption {
    Tag(Tag),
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
    pub fn string(&self) -> String {
        let operator = match self.operator {
            Operator::Contains => "contains",
            Operator::StartsWith => "starts-with",
            Operator::Equal => "==",
            Operator::Not => "!=",
        };

        let option = match self.option {
            FilterOption::Tag(ref tag) => match tag {
                Tag::Any => "any",
                Tag::Artist => "artist",
                Tag::Title => "title",
                _ => "lazy",
            },
            FilterOption::File => "file",
            FilterOption::Base => "base",
        };

        format!("({option} {operator} '{}')", self.value)
    }
}
