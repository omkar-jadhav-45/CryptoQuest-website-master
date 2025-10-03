use std::collections::HashMap;
use std::fmt;
use std::error::Error;
use std::sync::{Arc, Mutex};

/// SQL Database Query System in Rust
/// Enables users to query databases and retrieve specific data based on various criteria
/// Includes SELECT statements, WHERE clauses, ORDER BY, JOINs, and aggregate functions

/// Custom error type for SQL operations
#[derive(Debug)]
pub enum SqlError {
    ConnectionError(String),
    QueryError(String),
    InvalidSyntax(String),
    TableNotFound(String),
    ColumnNotFound(String),
}

impl fmt::Display for SqlError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SqlError::ConnectionError(msg) => write!(f, "Connection Error: {}", msg),
            SqlError::QueryError(msg) => write!(f, "Query Error: {}", msg),
            SqlError::InvalidSyntax(msg) => write!(f, "Invalid Syntax: {}", msg),
            SqlError::TableNotFound(msg) => write!(f, "Table Not Found: {}", msg),
            SqlError::ColumnNotFound(msg) => write!(f, "Column Not Found: {}", msg),
        }
    }
}

impl Error for SqlError {}

/// Represents a database row as a HashMap of column names to values
pub type Row = HashMap<String, SqlValue>;
pub type QueryResult = Vec<Row>;

/// SQL data types
#[derive(Debug, Clone, PartialEq)]
pub enum SqlValue {
    Integer(i64),
    Float(f64),
    Text(String),
    Boolean(bool),
    Null,
}

impl fmt::Display for SqlValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SqlValue::Integer(i) => write!(f, "{}", i),
            SqlValue::Float(fl) => write!(f, "{:.2}", fl),
            SqlValue::Text(s) => write!(f, "{}", s),
            SqlValue::Boolean(b) => write!(f, "{}", b),
            SqlValue::Null => write!(f, "NULL"),
        }
    }
}

impl SqlValue {
    pub fn as_string(&self) -> String {
        match self {
            SqlValue::Integer(i) => i.to_string(),
            SqlValue::Float(f) => f.to_string(),
            SqlValue::Text(s) => s.clone(),
            SqlValue::Boolean(b) => b.to_string(),
            SqlValue::Null => "NULL".to_string(),
        }
    }
    
    pub fn as_integer(&self) -> Option<i64> {
        match self {
            SqlValue::Integer(i) => Some(*i),
            SqlValue::Float(f) => Some(*f as i64),
            SqlValue::Text(s) => s.parse().ok(),
            _ => None,
        }
    }
    
    pub fn as_float(&self) -> Option<f64> {
        match self {
            SqlValue::Float(f) => Some(*f),
            SqlValue::Integer(i) => Some(*i as f64),
            SqlValue::Text(s) => s.parse().ok(),
            _ => None,
        }
    }
}

/// Database table structure
#[derive(Clone, Debug)]
pub struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
}

impl Table {
    pub fn new(name: String, columns: Vec<String>) -> Self {
        Table {
            name,
            columns,
            rows: Vec::new(),
        }
    }
    
    pub fn insert_row(&mut self, row: Row) -> Result<(), SqlError> {
        // Validate that all required columns are present
        for column in &self.columns {
            if !row.contains_key(column) {
                return Err(SqlError::ColumnNotFound(format!("Column '{}' is required", column)));
            }
        }
        self.rows.push(row);
        Ok(())
    }
    
    pub fn get_row_count(&self) -> usize {
        self.rows.len()
    }
}

/// Mock database for demonstration
pub struct Database {
    tables: Arc<Mutex<HashMap<String, Table>>>,
    connection_string: String,
    is_connected: bool,
}

impl Database {
    pub fn new() -> Self {
        Database {
            tables: Arc::new(Mutex::new(HashMap::new())),
            connection_string: String::new(),
            is_connected: false,
        }
    }
    
    pub fn connect(&mut self, connection_string: &str) -> Result<(), SqlError> {
        println!("🔌 Connecting to database: {}", connection_string);
        self.connection_string = connection_string.to_string();
        self.is_connected = true;
        
        // Initialize with sample data
        self.create_sample_data()?;
        
        println!("✅ Database connected successfully");
        Ok(())
    }
    
    pub fn disconnect(&mut self) {
        self.is_connected = false;
        println!("🔌 Database disconnected");
    }
    
    fn create_sample_data(&mut self) -> Result<(), SqlError> {
        let mut tables = self.tables.lock().unwrap();
        
        // Create Users table
        let mut users_table = Table::new(
            "users".to_string(),
            vec!["id".to_string(), "name".to_string(), "email".to_string(), "age".to_string(), "department_id".to_string()]
        );
        
        // Insert sample users
        let users_data = vec![
            (1, "John Doe", "john@example.com", 30, 1),
            (2, "Jane Smith", "jane@example.com", 25, 2),
            (3, "Bob Johnson", "bob@example.com", 35, 1),
            (4, "Alice Brown", "alice@example.com", 28, 3),
            (5, "Charlie Wilson", "charlie@example.com", 32, 2),
            (6, "Diana Davis", "diana@example.com", 27, 1),
        ];
        
        for (id, name, email, age, dept_id) in users_data {
            let mut row = HashMap::new();
            row.insert("id".to_string(), SqlValue::Integer(id));
            row.insert("name".to_string(), SqlValue::Text(name.to_string()));
            row.insert("email".to_string(), SqlValue::Text(email.to_string()));
            row.insert("age".to_string(), SqlValue::Integer(age));
            row.insert("department_id".to_string(), SqlValue::Integer(dept_id));
            users_table.insert_row(row)?;
        }
        
        // Create Departments table
        let mut departments_table = Table::new(
            "departments".to_string(),
            vec!["id".to_string(), "name".to_string(), "budget".to_string()]
        );
        
        let departments_data = vec![
            (1, "Engineering", 100000.0),
            (2, "Marketing", 75000.0),
            (3, "Sales", 80000.0),
        ];
        
        for (id, name, budget) in departments_data {
            let mut row = HashMap::new();
            row.insert("id".to_string(), SqlValue::Integer(id));
            row.insert("name".to_string(), SqlValue::Text(name.to_string()));
            row.insert("budget".to_string(), SqlValue::Float(budget));
            departments_table.insert_row(row)?;
        }
        
        // Create Orders table
        let mut orders_table = Table::new(
            "orders".to_string(),
            vec!["id".to_string(), "user_id".to_string(), "product".to_string(), "amount".to_string(), "order_date".to_string()]
        );
        
        let orders_data = vec![
            (1, 1, "Laptop", 999.99, "2024-01-15"),
            (2, 2, "Mouse", 29.99, "2024-01-16"),
            (3, 1, "Keyboard", 79.99, "2024-01-17"),
            (4, 3, "Monitor", 299.99, "2024-01-18"),
            (5, 2, "Webcam", 89.99, "2024-01-19"),
        ];
        
        for (id, user_id, product, amount, date) in orders_data {
            let mut row = HashMap::new();
            row.insert("id".to_string(), SqlValue::Integer(id));
            row.insert("user_id".to_string(), SqlValue::Integer(user_id));
            row.insert("product".to_string(), SqlValue::Text(product.to_string()));
            row.insert("amount".to_string(), SqlValue::Float(amount));
            row.insert("order_date".to_string(), SqlValue::Text(date.to_string()));
            orders_table.insert_row(row)?;
        }
        
        tables.insert("users".to_string(), users_table);
        tables.insert("departments".to_string(), departments_table);
        tables.insert("orders".to_string(), orders_table);
        
        Ok(())
    }
    
    /// Basic SELECT query with optional WHERE clause and ORDER BY
    pub fn select(&self, query: &SelectQuery) -> Result<QueryResult, SqlError> {
        if !self.is_connected {
            return Err(SqlError::ConnectionError("Not connected to database".to_string()));
        }
        
        let tables = self.tables.lock().unwrap();
        let table = tables.get(&query.table)
            .ok_or_else(|| SqlError::TableNotFound(query.table.clone()))?;
        
        println!("📊 Executing SELECT query on table '{}'", query.table);
        
        let mut result = table.rows.clone();
        
        // Apply WHERE clause
        if let Some(ref condition) = query.where_clause {
            result = self.apply_where_clause(result, condition)?;
        }
        
        // Apply ORDER BY
        if let Some(ref order_by) = query.order_by {
            self.apply_order_by(&mut result, order_by)?;
        }
        
        // Select specific columns
        if !query.columns.is_empty() && !query.columns.contains(&"*".to_string()) {
            result = self.select_columns(result, &query.columns)?;
        }
        
        // Apply LIMIT
        if let Some(limit) = query.limit {
            result.truncate(limit);
        }
        
        println!("✅ Query executed successfully, {} rows returned", result.len());
        Ok(result)
    }
    
    fn apply_where_clause(&self, rows: Vec<Row>, condition: &WhereCondition) -> Result<Vec<Row>, SqlError> {
        let filtered: Vec<Row> = rows.into_iter()
            .filter(|row| self.evaluate_condition(row, condition))
            .collect();
        
        println!("🔍 WHERE clause applied, {} rows match condition", filtered.len());
        Ok(filtered)
    }
    
    fn evaluate_condition(&self, row: &Row, condition: &WhereCondition) -> bool {
        match condition {
            WhereCondition::Simple { column, operator, value } => {
                if let Some(row_value) = row.get(column) {
                    self.compare_values(row_value, operator, value)
                } else {
                    false
                }
            }
            WhereCondition::And(left, right) => {
                self.evaluate_condition(row, left) && self.evaluate_condition(row, right)
            }
            WhereCondition::Or(left, right) => {
                self.evaluate_condition(row, left) || self.evaluate_condition(row, right)
            }
        }
    }
    
    fn compare_values(&self, left: &SqlValue, operator: &ComparisonOperator, right: &SqlValue) -> bool {
        match operator {
            ComparisonOperator::Equals => left == right,
            ComparisonOperator::NotEquals => left != right,
            ComparisonOperator::GreaterThan => {
                match (left.as_float(), right.as_float()) {
                    (Some(l), Some(r)) => l > r,
                    _ => false,
                }
            }
            ComparisonOperator::LessThan => {
                match (left.as_float(), right.as_float()) {
                    (Some(l), Some(r)) => l < r,
                    _ => false,
                }
            }
            ComparisonOperator::GreaterOrEqual => {
                match (left.as_float(), right.as_float()) {
                    (Some(l), Some(r)) => l >= r,
                    _ => false,
                }
            }
            ComparisonOperator::LessOrEqual => {
                match (left.as_float(), right.as_float()) {
                    (Some(l), Some(r)) => l <= r,
                    _ => false,
                }
            }
            ComparisonOperator::Like => {
                match (left, right) {
                    (SqlValue::Text(text), SqlValue::Text(pattern)) => {
                        let pattern = pattern.replace('%', ".*").replace('_', ".");
                        regex_like(&pattern, text)
                    }
                    _ => false,
                }
            }
        }
    }
    
    fn apply_order_by(&self, rows: &mut Vec<Row>, order_by: &OrderBy) -> Result<(), SqlError> {
        rows.sort_by(|a, b| {
            let a_val = a.get(&order_by.column).unwrap_or(&SqlValue::Null);
            let b_val = b.get(&order_by.column).unwrap_or(&SqlValue::Null);
            
            let comparison = match (a_val, b_val) {
                (SqlValue::Integer(a), SqlValue::Integer(b)) => a.cmp(b),
                (SqlValue::Float(a), SqlValue::Float(b)) => a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal),
                (SqlValue::Text(a), SqlValue::Text(b)) => a.cmp(b),
                (SqlValue::Boolean(a), SqlValue::Boolean(b)) => a.cmp(b),
                _ => std::cmp::Ordering::Equal,
            };
            
            match order_by.direction {
                OrderDirection::Asc => comparison,
                OrderDirection::Desc => comparison.reverse(),
            }
        });
        
        println!("📊 Results ordered by {} {}", order_by.column, 
                match order_by.direction {
                    OrderDirection::Asc => "ASC",
                    OrderDirection::Desc => "DESC",
                });
        Ok(())
    }
    
    fn select_columns(&self, rows: Vec<Row>, columns: &[String]) -> Result<Vec<Row>, SqlError> {
        let result: Vec<Row> = rows.into_iter()
            .map(|row| {
                let mut new_row = HashMap::new();
                for column in columns {
                    if let Some(value) = row.get(column) {
                        new_row.insert(column.clone(), value.clone());
                    }
                }
                new_row
            })
            .collect();
        
        println!("📋 Selected columns: {}", columns.join(", "));
        Ok(result)
    }
    
    /// Perform JOIN operations
    pub fn join(&self, query: &JoinQuery) -> Result<QueryResult, SqlError> {
        let tables = self.tables.lock().unwrap();
        
        let left_table = tables.get(&query.left_table)
            .ok_or_else(|| SqlError::TableNotFound(query.left_table.clone()))?;
        let right_table = tables.get(&query.right_table)
            .ok_or_else(|| SqlError::TableNotFound(query.right_table.clone()))?;
        
        println!("🔗 Performing {} JOIN between '{}' and '{}'", 
                match query.join_type {
                    JoinType::Inner => "INNER",
                    JoinType::Left => "LEFT",
                    JoinType::Right => "RIGHT",
                },
                query.left_table, query.right_table);
        
        let mut result = Vec::new();
        
        for left_row in &left_table.rows {
            let mut found_match = false;
            
            for right_row in &right_table.rows {
                if self.join_condition_matches(left_row, right_row, &query.on_condition) {
                    let mut joined_row = left_row.clone();
                    
                    // Add right table columns with prefix to avoid conflicts
                    for (key, value) in right_row {
                        let prefixed_key = format!("{}_{}", query.right_table, key);
                        joined_row.insert(prefixed_key, value.clone());
                    }
                    
                    result.push(joined_row);
                    found_match = true;
                }
            }
            
            // For LEFT JOIN, include left rows even without matches
            if !found_match && query.join_type == JoinType::Left {
                result.push(left_row.clone());
            }
        }
        
        println!("✅ JOIN completed, {} rows returned", result.len());
        Ok(result)
    }
    
    fn join_condition_matches(&self, left_row: &Row, right_row: &Row, condition: &JoinCondition) -> bool {
        if let (Some(left_val), Some(right_val)) = (left_row.get(&condition.left_column), right_row.get(&condition.right_column)) {
            left_val == right_val
        } else {
            false
        }
    }
    
    /// Aggregate functions (COUNT, SUM, AVG, MAX, MIN)
    pub fn aggregate(&self, query: &AggregateQuery) -> Result<QueryResult, SqlError> {
        let tables = self.tables.lock().unwrap();
        let table = tables.get(&query.table)
            .ok_or_else(|| SqlError::TableNotFound(query.table.clone()))?;
        
        println!("📈 Executing aggregate query on table '{}'", query.table);
        
        let mut rows = table.rows.clone();
        
        // Apply WHERE clause
        if let Some(ref condition) = query.where_clause {
            rows = self.apply_where_clause(rows, condition)?;
        }
        
        let mut result_row = HashMap::new();
        
        match &query.function {
            AggregateFunction::Count => {
                result_row.insert("count".to_string(), SqlValue::Integer(rows.len() as i64));
            }
            AggregateFunction::Sum(column) => {
                let sum = self.calculate_sum(&rows, column)?;
                result_row.insert("sum".to_string(), SqlValue::Float(sum));
            }
            AggregateFunction::Avg(column) => {
                let sum = self.calculate_sum(&rows, column)?;
                let avg = sum / rows.len() as f64;
                result_row.insert("avg".to_string(), SqlValue::Float(avg));
            }
            AggregateFunction::Max(column) => {
                let max = self.find_max(&rows, column)?;
                result_row.insert("max".to_string(), max);
            }
            AggregateFunction::Min(column) => {
                let min = self.find_min(&rows, column)?;
                result_row.insert("min".to_string(), min);
            }
        }
        
        println!("✅ Aggregate query completed");
        Ok(vec![result_row])
    }
    
    fn calculate_sum(&self, rows: &[Row], column: &str) -> Result<f64, SqlError> {
        let mut sum = 0.0;
        for row in rows {
            if let Some(value) = row.get(column) {
                if let Some(num) = value.as_float() {
                    sum += num;
                }
            }
        }
        Ok(sum)
    }
    
    fn find_max(&self, rows: &[Row], column: &str) -> Result<SqlValue, SqlError> {
        let mut max_val = None;
        
        for row in rows {
            if let Some(value) = row.get(column) {
                match max_val {
                    None => max_val = Some(value.clone()),
                    Some(ref current_max) => {
                        if let (Some(curr), Some(new)) = (current_max.as_float(), value.as_float()) {
                            if new > curr {
                                max_val = Some(value.clone());
                            }
                        }
                    }
                }
            }
        }
        
        max_val.ok_or_else(|| SqlError::QueryError("No values found for MAX".to_string()))
    }
    
    fn find_min(&self, rows: &[Row], column: &str) -> Result<SqlValue, SqlError> {
        let mut min_val = None;
        
        for row in rows {
            if let Some(value) = row.get(column) {
                match min_val {
                    None => min_val = Some(value.clone()),
                    Some(ref current_min) => {
                        if let (Some(curr), Some(new)) = (current_min.as_float(), value.as_float()) {
                            if new < curr {
                                min_val = Some(value.clone());
                            }
                        }
                    }
                }
            }
        }
        
        min_val.ok_or_else(|| SqlError::QueryError("No values found for MIN".to_string()))
    }
}

/// Query structures for different SQL operations

#[derive(Debug)]
pub struct SelectQuery {
    pub columns: Vec<String>,
    pub table: String,
    pub where_clause: Option<WhereCondition>,
    pub order_by: Option<OrderBy>,
    pub limit: Option<usize>,
}

#[derive(Debug)]
pub enum WhereCondition {
    Simple {
        column: String,
        operator: ComparisonOperator,
        value: SqlValue,
    },
    And(Box<WhereCondition>, Box<WhereCondition>),
    Or(Box<WhereCondition>, Box<WhereCondition>),
}

#[derive(Debug)]
pub enum ComparisonOperator {
    Equals,
    NotEquals,
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
    Like,
}

#[derive(Debug)]
pub struct OrderBy {
    pub column: String,
    pub direction: OrderDirection,
}

#[derive(Debug)]
pub enum OrderDirection {
    Asc,
    Desc,
}

#[derive(Debug)]
pub struct JoinQuery {
    pub left_table: String,
    pub right_table: String,
    pub join_type: JoinType,
    pub on_condition: JoinCondition,
}

#[derive(Debug, PartialEq)]
pub enum JoinType {
    Inner,
    Left,
    Right,
}

#[derive(Debug)]
pub struct JoinCondition {
    pub left_column: String,
    pub right_column: String,
}

#[derive(Debug)]
pub struct AggregateQuery {
    pub table: String,
    pub function: AggregateFunction,
    pub where_clause: Option<WhereCondition>,
}

#[derive(Debug)]
pub enum AggregateFunction {
    Count,
    Sum(String),
    Avg(String),
    Max(String),
    Min(String),
}

/// Helper functions
fn regex_like(pattern: &str, text: &str) -> bool {
    // Simple pattern matching for LIKE operator
    if pattern.contains(".*") {
        let parts: Vec<&str> = pattern.split(".*").collect();
        if parts.len() == 2 {
            text.starts_with(parts[0]) && text.ends_with(parts[1])
        } else {
            false
        }
    } else {
        text == pattern
    }
}

/// Display query results in a formatted table
pub fn display_results(results: &QueryResult) {
    if results.is_empty() {
        println!("📊 No results found");
        return;
    }
    
    // Get all column names
    let mut columns: Vec<String> = results[0].keys().cloned().collect();
    columns.sort();
    
    // Print header
    println!("\n📊 Query Results:");
    println!("{}", "=".repeat(80));
    print!("|");
    for column in &columns {
        print!(" {:15} |", column);
    }
    println!();
    println!("{}", "=".repeat(80));
    
    // Print rows
    for row in results {
        print!("|");
        for column in &columns {
            let value = row.get(column).unwrap_or(&SqlValue::Null);
            print!(" {:15} |", format!("{}", value));
        }
        println!();
    }
    println!("{}", "=".repeat(80));
    println!("Total rows: {}\n", results.len());
}

/// Main demonstration function
fn main() -> Result<(), Box<dyn Error>> {
    println!("🗄️  SQL Database Query System Demo");
    println!("==================================");
    
    // Initialize database
    let mut db = Database::new();
    db.connect("sqlite://demo.db")?;
    
    // Example 1: Basic SELECT query
    println!("\n1. 📋 Basic SELECT Query");
    let query = SelectQuery {
        columns: vec!["*".to_string()],
        table: "users".to_string(),
        where_clause: None,
        order_by: None,
        limit: None,
    };
    
    let results = db.select(&query)?;
    display_results(&results);
    
    // Example 2: SELECT with specific columns
    println!("\n2. 📝 SELECT Specific Columns");
    let query = SelectQuery {
        columns: vec!["name".to_string(), "email".to_string(), "age".to_string()],
        table: "users".to_string(),
        where_clause: None,
        order_by: None,
        limit: None,
    };
    
    let results = db.select(&query)?;
    display_results(&results);
    
    // Example 3: WHERE clause with simple condition
    println!("\n3. 🔍 WHERE Clause - Age Greater Than 30");
    let query = SelectQuery {
        columns: vec!["*".to_string()],
        table: "users".to_string(),
        where_clause: Some(WhereCondition::Simple {
            column: "age".to_string(),
            operator: ComparisonOperator::GreaterThan,
            value: SqlValue::Integer(30),
        }),
        order_by: None,
        limit: None,
    };
    
    let results = db.select(&query)?;
    display_results(&results);
    
    // Example 4: WHERE clause with LIKE operator
    println!("\n4. 🔍 WHERE Clause - Name LIKE '%John%'");
    let query = SelectQuery {
        columns: vec!["*".to_string()],
        table: "users".to_string(),
        where_clause: Some(WhereCondition::Simple {
            column: "name".to_string(),
            operator: ComparisonOperator::Like,
            value: SqlValue::Text("%John%".to_string()),
        }),
        order_by: None,
        limit: None,
    };
    
    let results = db.select(&query)?;
    display_results(&results);
    
    // Example 5: Complex WHERE clause with AND
    println!("\n5. 🔍 Complex WHERE - Age > 25 AND department_id = 1");
    let query = SelectQuery {
        columns: vec!["*".to_string()],
        table: "users".to_string(),
        where_clause: Some(WhereCondition::And(
            Box::new(WhereCondition::Simple {
                column: "age".to_string(),
                operator: ComparisonOperator::GreaterThan,
                value: SqlValue::Integer(25),
            }),
            Box::new(WhereCondition::Simple {
                column: "department_id".to_string(),
                operator: ComparisonOperator::Equals,
                value: SqlValue::Integer(1),
            }),
        )),
        order_by: None,
        limit: None,
    };
    
    let results = db.select(&query)?;
    display_results(&results);
    
    // Example 6: ORDER BY clause
    println!("\n6. 📊 ORDER BY Age DESC");
    let query = SelectQuery {
        columns: vec!["name".to_string(), "age".to_string()],
        table: "users".to_string(),
        where_clause: None,
        order_by: Some(OrderBy {
            column: "age".to_string(),
            direction: OrderDirection::Desc,
        }),
        limit: None,
    };
    
    let results = db.select(&query)?;
    display_results(&results);
    
    // Example 7: LIMIT clause
    println!("\n7. 📏 LIMIT Results to 3 rows");
    let query = SelectQuery {
        columns: vec!["*".to_string()],
        table: "users".to_string(),
        where_clause: None,
        order_by: Some(OrderBy {
            column: "name".to_string(),
            direction: OrderDirection::Asc,
        }),
        limit: Some(3),
    };
    
    let results = db.select(&query)?;
    display_results(&results);
    
    // Example 8: INNER JOIN
    println!("\n8. 🔗 INNER JOIN - Users with Departments");
    let join_query = JoinQuery {
        left_table: "users".to_string(),
        right_table: "departments".to_string(),
        join_type: JoinType::Inner,
        on_condition: JoinCondition {
            left_column: "department_id".to_string(),
            right_column: "id".to_string(),
        },
    };
    
    let results = db.join(&join_query)?;
    display_results(&results);
    
    // Example 9: Aggregate functions
    println!("\n9. 📈 Aggregate Functions");
    
    // COUNT
    let count_query = AggregateQuery {
        table: "users".to_string(),
        function: AggregateFunction::Count,
        where_clause: None,
    };
    let results = db.aggregate(&count_query)?;
    println!("Total users:");
    display_results(&results);
    
    // AVG age
    let avg_query = AggregateQuery {
        table: "users".to_string(),
        function: AggregateFunction::Avg("age".to_string()),
        where_clause: None,
    };
    let results = db.aggregate(&avg_query)?;
    println!("Average age:");
    display_results(&results);
    
    // SUM of order amounts
    let sum_query = AggregateQuery {
        table: "orders".to_string(),
        function: AggregateFunction::Sum("amount".to_string()),
        where_clause: None,
    };
    let results = db.aggregate(&sum_query)?;
    println!("Total order amount:");
    display_results(&results);
    
    // MAX age
    let max_query = AggregateQuery {
        table: "users".to_string(),
        function: AggregateFunction::Max("age".to_string()),
        where_clause: None,
    };
    let results = db.aggregate(&max_query)?;
    println!("Maximum age:");
    display_results(&results);
    
    // Example 10: Complex query with WHERE and ORDER BY
    println!("\n10. 🎯 Complex Query - Orders > $50 ordered by amount DESC");
    let query = SelectQuery {
        columns: vec!["product".to_string(), "amount".to_string(), "order_date".to_string()],
        table: "orders".to_string(),
        where_clause: Some(WhereCondition::Simple {
            column: "amount".to_string(),
            operator: ComparisonOperator::GreaterThan,
            value: SqlValue::Float(50.0),
        }),
        order_by: Some(OrderBy {
            column: "amount".to_string(),
            direction: OrderDirection::Desc,
        }),
        limit: None,
    };
    
    let results = db.select(&query)?;
    display_results(&results);
    
    // Disconnect database
    db.disconnect();
    
    println!("✅ All SQL operations completed successfully!");
    println!("\n🎯 SQL Features Demonstrated:");
    println!("   • SELECT statements with column selection");
    println!("   • WHERE clauses with various operators (=, >, <, LIKE)");
    println!("   • Complex WHERE conditions (AND, OR)");
    println!("   • ORDER BY with ASC/DESC");
    println!("   • LIMIT clause");
    println!("   • INNER JOIN operations");
    println!("   • Aggregate functions (COUNT, SUM, AVG, MAX, MIN)");
    println!("   • Database connection management");
    println!("   • Error handling and validation");
    println!("   • Formatted result display");
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_basic_select() -> Result<(), SqlError> {
        let mut db = Database::new();
        db.connect("test.db")?;
        
        let query = SelectQuery {
            columns: vec!["*".to_string()],
            table: "users".to_string(),
            where_clause: None,
            order_by: None,
            limit: None,
        };
        
        let results = db.select(&query)?;
        assert!(!results.is_empty());
        Ok(())
    }
    
    #[test]
    fn test_where_clause() -> Result<(), SqlError> {
        let mut db = Database::new();
        db.connect("test.db")?;
        
        let query = SelectQuery {
            columns: vec!["*".to_string()],
            table: "users".to_string(),
            where_clause: Some(WhereCondition::Simple {
                column: "age".to_string(),
                operator: ComparisonOperator::GreaterThan,
                value: SqlValue::Integer(30),
            }),
            order_by: None,
            limit: None,
        };
        
        let results = db.select(&query)?;
        
        // Verify all returned users have age > 30
        for row in results {
            if let Some(SqlValue::Integer(age)) = row.get("age") {
                assert!(*age > 30);
            }
        }
        
        Ok(())
    }
    
    #[test]
    fn test_aggregate_count() -> Result<(), SqlError> {
        let mut db = Database::new();
        db.connect("test.db")?;
        
        let query = AggregateQuery {
            table: "users".to_string(),
            function: AggregateFunction::Count,
            where_clause: None,
        };
        
        let results = db.aggregate(&query)?;
        assert_eq!(results.len(), 1);
        
        if let Some(SqlValue::Integer(count)) = results[0].get("count") {
            assert!(*count > 0);
        }
        
        Ok(())
    }
    
    #[test]
    fn test_join_operation() -> Result<(), SqlError> {
        let mut db = Database::new();
        db.connect("test.db")?;
        
        let join_query = JoinQuery {
            left_table: "users".to_string(),
            right_table: "departments".to_string(),
            join_type: JoinType::Inner,
            on_condition: JoinCondition {
                left_column: "department_id".to_string(),
                right_column: "id".to_string(),
            },
        };
        
        let results = db.join(&join_query)?;
        assert!(!results.is_empty());
        
        // Verify join results contain columns from both tables
        for row in &results {
            assert!(row.contains_key("name")); // from users
            assert!(row.contains_key("departments_name")); // from departments
        }
        
        Ok(())
    }
}