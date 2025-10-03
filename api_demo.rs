/// API Integration Demo - Simplified Version for Immediate Execution
/// This demonstrates the core concepts without requiring full compilation

use std::collections::HashMap;
use std::thread;
use std::time::Duration;

fn main() {
    println!("🌐 API Integration Framework Demo");
    println!("=================================");
    
    demo_api_client();
    demo_service_registry();
    demo_message_queue();
    demo_authentication();
    demo_api_gateway();
    
    println!("\n✅ API Integration Demo Complete!");
    println!("\n🎯 Real-world Applications:");
    println!("   • Microservices communication");
    println!("   • Third-party API integration");  
    println!("   • Database connectivity");
    println!("   • Real-time notifications");
    println!("   • Service mesh architecture");
    println!("   • Event-driven systems");
}

fn demo_api_client() {
    println!("\n1. 📡 HTTP API Client Simulation");
    println!("Making API calls to external services...");
    
    // Simulate API calls
    let apis = vec![
        ("GET /users", "Fetching user list"),
        ("POST /orders", "Creating new order"),
        ("PUT /products/123", "Updating product"),
        ("DELETE /sessions/456", "Logging out user"),
    ];
    
    for (endpoint, description) in apis {
        println!("  {} - {}", endpoint, description);
        thread::sleep(Duration::from_millis(100)); // Simulate network delay
        println!("    ✅ Response: 200 OK");
    }
}

fn demo_service_registry() {
    println!("\n2. 🏢 Service Registry Simulation");
    println!("Registering and discovering microservices...");
    
    let mut registry = HashMap::new();
    
    let services = vec![
        ("user-service", "localhost:8001"),
        ("order-service", "localhost:8002"),
        ("payment-service", "localhost:8003"),
        ("notification-service", "localhost:8004"),
    ];
    
    for (name, address) in &services {
        registry.insert(name.to_string(), address.to_string());
        println!("  ✅ Registered: {} at {}", name, address);
    }
    
    println!("  🔍 Service Discovery:");
    for (name, address) in &registry {
        println!("    {} -> {}", name, address);
    }
}

fn demo_message_queue() {
    println!("\n3. 📨 Message Queue Simulation");
    println!("Asynchronous inter-service communication...");
    
    let mut queue = Vec::new();
    
    let messages = vec![
        "UserRegistered: user_id=123",
        "OrderPlaced: order_id=456, user_id=123",
        "PaymentProcessed: payment_id=789, order_id=456",
        "NotificationSent: user_id=123, type=email",
    ];
    
    // Publish messages
    for message in &messages {
        queue.push(message.to_string());
        println!("  📤 Published: {}", message);
        thread::sleep(Duration::from_millis(50));
    }
    
    // Consume messages
    while let Some(message) = queue.pop() {
        println!("  📥 Consumed: {}", message);
        thread::sleep(Duration::from_millis(30));
    }
}

fn demo_authentication() {
    println!("\n4. 🔐 Authentication & Authorization");
    println!("Secure API access management...");
    
    let mut tokens = HashMap::new();
    
    // Simulate OAuth2 flow
    let users = vec![
        ("alice@example.com", "admin"),
        ("bob@example.com", "user"),
        ("charlie@example.com", "viewer"),
    ];
    
    for (email, role) in &users {
        let token = format!("jwt_token_{}_{}", role, chrono::Utc::now().timestamp());
        tokens.insert(email.to_string(), token.clone());
        println!("  🔑 Authenticated: {} ({}) -> Token: {}...", email, role, &token[..20]);
    }
    
    // Validate tokens
    for (email, token) in &tokens {
        if token.starts_with("jwt_token_") {
            println!("  ✅ Token valid for: {}", email);
        }
    }
}

fn demo_api_gateway() {
    println!("\n5. 🛣️  API Gateway Simulation");
    println!("Request routing and rate limiting...");
    
    let mut routes = HashMap::new();
    routes.insert("/api/users", "user-service:8001");
    routes.insert("/api/orders", "order-service:8002");
    routes.insert("/api/payments", "payment-service:8003");
    
    let requests = vec![
        ("192.168.1.100", "/api/users"),
        ("192.168.1.101", "/api/orders"),
        ("192.168.1.100", "/api/payments"),
        ("192.168.1.102", "/api/users"),
    ];
    
    let mut rate_limits = HashMap::new();
    
    for (client_ip, path) in &requests {
        // Rate limiting check
        let count = rate_limits.entry(client_ip.to_string()).or_insert(0);
        *count += 1;
        
        if *count > 3 {
            println!("  ❌ Rate limit exceeded for {}", client_ip);
            continue;
        }
        
        // Route request
        if let Some(service) = routes.get(path) {
            println!("  🔀 Routing {} {} -> {}", client_ip, path, service);
        } else {
            println!("  ❌ Route not found: {}", path);
        }
        
        thread::sleep(Duration::from_millis(25));
    }
}

// Mock chrono module for timestamp
mod chrono {
    pub struct Utc;
    
    impl Utc {
        pub fn now() -> Self {
            Utc
        }
        
        pub fn timestamp(&self) -> i64 {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
        }
    }
}