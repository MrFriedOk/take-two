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
