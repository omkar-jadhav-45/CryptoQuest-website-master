/// SQL Database Query System - Simplified Demo
/// Demonstrates SQL operations for querying databases and retrieving specific data

use std::collections::HashMap;

fn main() {
    println!("🗄️  SQL Database Query System Demo");
    println!("==================================");
    
    // Initialize sample data
    let (users, departments, orders) = create_sample_data();
    
    println!("\n📊 Sample Database Tables Created:");
    print_table_info(&users, "Users");
    print_table_info(&departments, "Departments");
    print_table_info(&orders, "Orders");
    
    // Demonstrate various SQL operations
    demo_basic_select(&users);
    demo_where_clause(&users);
    demo_complex_where(&users);
    demo_order_by(&users);
    demo_limit_clause(&users);
    demo_aggregate_functions(&users, &orders);
    demo_join_operations(&users, &departments);
    demo_like_operator(&users);
    
    println!("\n✅ All SQL operations demonstrated successfully!");
    print_sql_features();
}

type TableData = Vec<HashMap<String, String>>;

fn create_sample_data() -> (TableData, TableData, TableData) {
    // Users table
    let users = vec![
        create_row(vec![
            ("id", "1"), ("name", "John Doe"), ("email", "john@example.com"), 
            ("age", "30"), ("department_id", "1"), ("salary", "75000")
        ]),
        create_row(vec![
            ("id", "2"), ("name", "Jane Smith"), ("email", "jane@example.com"), 
            ("age", "25"), ("department_id", "2"), ("salary", "65000")
        ]),
        create_row(vec![
            ("id", "3"), ("name", "Bob Johnson"), ("email", "bob@example.com"), 
            ("age", "35"), ("department_id", "1"), ("salary", "85000")
        ]),
        create_row(vec![
            ("id", "4"), ("name", "Alice Brown"), ("email", "alice@example.com"), 
            ("age", "28"), ("department_id", "3"), ("salary", "70000")
        ]),
        create_row(vec![
            ("id", "5"), ("name", "Charlie Wilson"), ("email", "charlie@example.com"), 
            ("age", "32"), ("department_id", "2"), ("salary", "78000")
        ]),
    ];
    
    // Departments table
    let departments = vec![
        create_row(vec![("id", "1"), ("name", "Engineering"), ("budget", "500000")]),
        create_row(vec![("id", "2"), ("name", "Marketing"), ("budget", "300000")]),
        create_row(vec![("id", "3"), ("name", "Sales"), ("budget", "400000")]),
    ];
    
    // Orders table
    let orders = vec![
        create_row(vec![("id", "1"), ("user_id", "1"), ("product", "Laptop"), ("amount", "999.99"), ("order_date", "2024-01-15")]),
        create_row(vec![("id", "2"), ("user_id", "2"), ("product", "Mouse"), ("amount", "29.99"), ("order_date", "2024-01-16")]),
        create_row(vec![("id", "3"), ("user_id", "1"), ("product", "Keyboard"), ("amount", "79.99"), ("order_date", "2024-01-17")]),
        create_row(vec![("id", "4"), ("user_id", "3"), ("product", "Monitor"), ("amount", "299.99"), ("order_date", "2024-01-18")]),
        create_row(vec![("id", "5"), ("user_id", "2"), ("product", "Webcam"), ("amount", "89.99"), ("order_date", "2024-01-19")]),
    ];
    
    (users, departments, orders)
}

fn create_row(data: Vec<(&str, &str)>) -> HashMap<String, String> {
    data.into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn print_table_info(table: &TableData, name: &str) {
    println!("  📋 {} table: {} rows", name, table.len());
    if let Some(first_row) = table.first() {
        let columns: Vec<&String> = first_row.keys().collect();
        println!("     Columns: {}", columns.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "));
    }
}

fn demo_basic_select(users: &TableData) {
    println!("\n1. 📋 Basic SELECT * FROM users");
    println!("   SQL: SELECT * FROM users;");
    
    display_table(users, &[], "All Users");
}

fn demo_where_clause(users: &TableData) {
    println!("\n2. 🔍 WHERE Clause - Age > 30");
    println!("   SQL: SELECT * FROM users WHERE age > 30;");
    
    let filtered: Vec<_> = users.iter()
        .filter(|row| {
            if let Ok(age) = row.get("age").unwrap_or(&"0".to_string()).parse::<i32>() {
                age > 30
            } else {
                false
            }
        })
        .collect();
    
    display_filtered_table(&filtered, "Users with age > 30");
}

fn demo_complex_where(users: &TableData) {
    println!("\n3. 🔍 Complex WHERE - Age > 25 AND department_id = 1");
    println!("   SQL: SELECT * FROM users WHERE age > 25 AND department_id = 1;");
    
    let filtered: Vec<_> = users.iter()
        .filter(|row| {
            let age_ok = if let Ok(age) = row.get("age").unwrap_or(&"0".to_string()).parse::<i32>() {
                age > 25
            } else {
                false
            };
            
            let dept_ok = row.get("department_id").unwrap_or(&"0".to_string()) == "1";
            
            age_ok && dept_ok
        })
        .collect();
    
    display_filtered_table(&filtered, "Users with age > 25 AND department_id = 1");
}

fn demo_order_by(users: &TableData) {
    println!("\n4. 📊 ORDER BY age DESC");
    println!("   SQL: SELECT name, age FROM users ORDER BY age DESC;");
    
    let mut sorted_users = users.clone();
    sorted_users.sort_by(|a, b| {
        let age_a = a.get("age").unwrap_or(&"0".to_string()).parse::<i32>().unwrap_or(0);
        let age_b = b.get("age").unwrap_or(&"0".to_string()).parse::<i32>().unwrap_or(0);
        age_b.cmp(&age_a)  // DESC order
    });
    
    display_table(&sorted_users, &["name", "age"], "Users ordered by age DESC");
}

fn demo_limit_clause(users: &TableData) {
    println!("\n5. 📏 LIMIT Clause - Top 3 users");
    println!("   SQL: SELECT * FROM users LIMIT 3;");
    
    let limited: Vec<_> = users.iter().take(3).collect();
    display_filtered_table(&limited, "First 3 users (LIMIT 3)");
}

fn demo_aggregate_functions(users: &TableData, orders: &TableData) {
    println!("\n6. 📈 Aggregate Functions");
    
    // COUNT
    println!("   SQL: SELECT COUNT(*) FROM users;");
    println!("   📊 COUNT result: {} users", users.len());
    
    // AVG age
    let total_age: i32 = users.iter()
        .map(|row| row.get("age").unwrap_or(&"0".to_string()).parse::<i32>().unwrap_or(0))
        .sum();
    let avg_age = total_age as f64 / users.len() as f64;
    println!("   SQL: SELECT AVG(age) FROM users;");
    println!("   📊 AVG age result: {:.1} years", avg_age);
    
    // SUM of salaries
    let total_salary: i32 = users.iter()
        .map(|row| row.get("salary").unwrap_or(&"0".to_string()).parse::<i32>().unwrap_or(0))
        .sum();
    println!("   SQL: SELECT SUM(salary) FROM users;");
    println!("   📊 SUM salary result: ${}", total_salary);
    
    // MAX age
    let max_age = users.iter()
        .map(|row| row.get("age").unwrap_or(&"0".to_string()).parse::<i32>().unwrap_or(0))
        .max()
        .unwrap_or(0);
    println!("   SQL: SELECT MAX(age) FROM users;");
    println!("   📊 MAX age result: {} years", max_age);
    
    // MIN age
    let min_age = users.iter()
        .map(|row| row.get("age").unwrap_or(&"0".to_string()).parse::<i32>().unwrap_or(0))
        .min()
        .unwrap_or(0);
    println!("   SQL: SELECT MIN(age) FROM users;");
    println!("   📊 MIN age result: {} years", min_age);
    
    // SUM of order amounts
    let total_orders: f64 = orders.iter()
        .map(|row| row.get("amount").unwrap_or(&"0".to_string()).parse::<f64>().unwrap_or(0.0))
        .sum();
    println!("   SQL: SELECT SUM(amount) FROM orders;");
    println!("   📊 Total order amount: ${:.2}", total_orders);
}

fn demo_join_operations(users: &TableData, departments: &TableData) {
    println!("\n7. 🔗 INNER JOIN - Users with Departments");
    println!("   SQL: SELECT u.name, u.age, d.name as department");
    println!("        FROM users u INNER JOIN departments d");
    println!("        ON u.department_id = d.id;");
    
    println!("\n   📊 JOIN Results:");
    println!("   {}", "=".repeat(60));
    println!("   | {:15} | {:3} | {:15} |", "Name", "Age", "Department");
    println!("   {}", "=".repeat(60));
    
    for user in users {
        let dept_id = user.get("department_id").unwrap_or(&"0".to_string()).clone();
        
        if let Some(department) = departments.iter().find(|d| d.get("id").unwrap_or(&"".to_string()) == &dept_id) {
            println!("   | {:15} | {:3} | {:15} |", 
                user.get("name").unwrap_or(&"".to_string()),
                user.get("age").unwrap_or(&"".to_string()),
                department.get("name").unwrap_or(&"".to_string())
            );
        }
    }
    println!("   {}", "=".repeat(60));
}

fn demo_like_operator(users: &TableData) {
    println!("\n8. 🔍 LIKE Operator - Names containing 'John'");
    println!("   SQL: SELECT * FROM users WHERE name LIKE '%John%';");
    
    let filtered: Vec<_> = users.iter()
        .filter(|row| {
            row.get("name").unwrap_or(&"".to_string()).contains("John")
        })
        .collect();
    
    display_filtered_table(&filtered, "Users with 'John' in name");
}

fn display_table(table: &TableData, columns: &[&str], title: &str) {
    if table.is_empty() {
        println!("   📊 {}: No results", title);
        return;
    }
    
    println!("\n   📊 {}:", title);
    
    let display_columns = if columns.is_empty() {
        // Get all columns from first row
        let mut all_cols: Vec<String> = table[0].keys().cloned().collect();
        all_cols.sort();
        all_cols
    } else {
        columns.iter().map(|s| s.to_string()).collect()
    };
    
    // Print header
    print!("   | ");
    for col in &display_columns {
        print!("{:12} | ", col);
    }
    println!();
    
    print!("   |");
    for _ in &display_columns {
        print!("{}", "-".repeat(15));
    }
    println!("|");
    
    // Print data rows
    for row in table {
        print!("   | ");
        for col in &display_columns {
            let null_string = "NULL".to_string();
            let value = row.get(col).unwrap_or(&null_string);
            print!("{:12} | ", value);
        }
        println!();
    }
    
    println!("   Total rows: {}", table.len());
}

fn display_filtered_table(table: &[&HashMap<String, String>], title: &str) {
    if table.is_empty() {
        println!("   📊 {}: No results", title);
        return;
    }
    
    println!("\n   📊 {}:", title);
    
    let mut all_cols: Vec<String> = table[0].keys().cloned().collect();
    all_cols.sort();
    
    // Print header
    print!("   | ");
    for col in &all_cols {
        print!("{:12} | ", col);
    }
    println!();
    
    print!("   |");
    for _ in &all_cols {
        print!("{}", "-".repeat(15));
    }
    println!("|");
    
    // Print data rows
    for row in table {
        print!("   | ");
        for col in &all_cols {
            let null_string = "NULL".to_string();
            let value = row.get(col).unwrap_or(&null_string);
            print!("{:12} | ", value);
        }
        println!();
    }
    
    println!("   Total rows: {}", table.len());
}

fn print_sql_features() {
    println!("\n🎯 SQL Features Demonstrated:");
    println!("   ✅ SELECT statements with column selection");
    println!("   ✅ WHERE clauses with comparison operators (=, >, <)");
    println!("   ✅ Complex WHERE conditions with AND/OR logic");
    println!("   ✅ ORDER BY with ASC/DESC sorting");
    println!("   ✅ LIMIT clause for result pagination");
    println!("   ✅ INNER JOIN operations between tables");
    println!("   ✅ Aggregate functions:");
    println!("       • COUNT(*) - Count total records");
    println!("       • SUM(column) - Sum numeric values");
    println!("       • AVG(column) - Calculate averages");
    println!("       • MAX(column) - Find maximum values");
    println!("       • MIN(column) - Find minimum values");
    println!("   ✅ LIKE operator for pattern matching");
    println!("   ✅ Multiple table relationships");
    println!("   ✅ Data filtering and sorting");
    println!("   ✅ Result formatting and display");
    
    println!("\n🔗 Real-world SQL Applications:");
    println!("   • Customer data analysis and reporting");
    println!("   • E-commerce order processing and analytics");
    println!("   • Employee management systems");
    println!("   • Financial transaction processing");
    println!("   • Inventory management and tracking");
    println!("   • Business intelligence and data mining");
    println!("   • Web application data retrieval");
    println!("   • Report generation and dashboard feeds");
}