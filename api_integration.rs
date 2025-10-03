use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::fmt;

/// API Integration and Service Communication Framework
/// Enables different software applications to communicate, exchange data, and integrate functionalities

/// HTTP Method enumeration for REST API operations
#[derive(Debug, Clone, PartialEq)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            HttpMethod::GET => write!(f, "GET"),
            HttpMethod::POST => write!(f, "POST"),
            HttpMethod::PUT => write!(f, "PUT"),
            HttpMethod::DELETE => write!(f, "DELETE"),
            HttpMethod::PATCH => write!(f, "PATCH"),
        }
    }
}

/// HTTP Response structure
#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status_code: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
}

impl HttpResponse {
    pub fn new(status_code: u16, body: String) -> Self {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "application/json".to_string());
        headers.insert("Content-Length".to_string(), body.len().to_string());
        
        HttpResponse {
            status_code,
            headers,
            body,
        }
    }
    
    pub fn to_http_string(&self) -> String {
        let status_text = match self.status_code {
            200 => "OK",
            201 => "Created",
            400 => "Bad Request",
            404 => "Not Found",
            500 => "Internal Server Error",
            _ => "Unknown",
        };
        
        let mut response = format!("HTTP/1.1 {} {}\r\n", self.status_code, status_text);
        
        for (key, value) in &self.headers {
            response.push_str(&format!("{}: {}\r\n", key, value));
        }
        
        response.push_str("\r\n");
        response.push_str(&self.body);
        response
    }
}

/// HTTP Request structure
#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: String,
}

impl HttpRequest {
    pub fn parse(request_str: &str) -> Result<Self, &'static str> {
        let lines: Vec<&str> = request_str.split("\r\n").collect();
        if lines.is_empty() {
            return Err("Empty request");
        }
        
        let request_line: Vec<&str> = lines[0].split_whitespace().collect();
        if request_line.len() < 2 {
            return Err("Invalid request line");
        }
        
        let method = match request_line[0] {
            "GET" => HttpMethod::GET,
            "POST" => HttpMethod::POST,
            "PUT" => HttpMethod::PUT,
            "DELETE" => HttpMethod::DELETE,
            "PATCH" => HttpMethod::PATCH,
            _ => return Err("Unsupported HTTP method"),
        };
        
        let path = request_line[1].to_string();
        let mut headers = HashMap::new();
        let mut body_start = 0;
        
        // Parse headers
        for (i, line) in lines.iter().enumerate().skip(1) {
            if line.is_empty() {
                body_start = i + 1;
                break;
            }
            
            if let Some(colon_pos) = line.find(':') {
                let key = line[..colon_pos].trim().to_string();
                let value = line[colon_pos + 1..].trim().to_string();
                headers.insert(key, value);
            }
        }
        
        // Parse body
        let body = if body_start < lines.len() {
            lines[body_start..].join("\r\n")
        } else {
            String::new()
        };
        
        Ok(HttpRequest {
            method,
            path,
            headers,
            body,
        })
    }
}

/// API Client for making HTTP requests to external services
pub struct ApiClient {
    base_url: String,
    default_headers: HashMap<String, String>,
}

impl ApiClient {
    pub fn new(base_url: String) -> Self {
        let mut default_headers = HashMap::new();
        default_headers.insert("User-Agent".to_string(), "RustAPIClient/1.0".to_string());
        default_headers.insert("Accept".to_string(), "application/json".to_string());
        
        ApiClient {
            base_url,
            default_headers,
        }
    }
    
    pub fn add_header(&mut self, key: String, value: String) {
        self.default_headers.insert(key, value);
    }
    
    pub fn set_auth_bearer(&mut self, token: String) {
        self.default_headers.insert("Authorization".to_string(), format!("Bearer {}", token));
    }
    
    pub fn set_auth_basic(&mut self, username: String, password: String) {
        let credentials = format!("{}:{}", username, password);
        let encoded = base64_encode(&credentials);
        self.default_headers.insert("Authorization".to_string(), format!("Basic {}", encoded));
    }
    
    /// Simulate HTTP GET request
    pub fn get(&self, endpoint: &str) -> Result<HttpResponse, Box<dyn std::error::Error>> {
        let url = format!("{}{}", self.base_url, endpoint);
        println!("GET {}", url);
        
        // Simulate API response
        thread::sleep(Duration::from_millis(100)); // Simulate network delay
        
        let response_body = match endpoint {
            "/users" => r#"[{"id": 1, "name": "Omkar Jadhav", "email": "omkarnjadhav6898.in@gmail.com"}]"#,
            "/products" => r#"[{"id": 1, "name": "Laptop", "price": 999.99}]"#,
            _ => r#"{"message": "Resource not found"}"#,
        };
        
        let status_code = if endpoint.starts_with("/users") || endpoint.starts_with("/products") {
            200
        } else {
            404
        };
        
        Ok(HttpResponse::new(status_code, response_body.to_string()))
    }
    
    /// Simulate HTTP POST request
    pub fn post(&self, endpoint: &str, data: &str) -> Result<HttpResponse, Box<dyn std::error::Error>> {
        let url = format!("{}{}", self.base_url, endpoint);
        println!("POST {} with data: {}", url, data);
        
        thread::sleep(Duration::from_millis(150)); // Simulate network delay
        
        let response_body = r#"{"message": "Resource created successfully", "id": 123}"#;
        Ok(HttpResponse::new(201, response_body.to_string()))
    }
    
    /// Simulate HTTP PUT request
    pub fn put(&self, endpoint: &str, data: &str) -> Result<HttpResponse, Box<dyn std::error::Error>> {
        let url = format!("{}{}", self.base_url, endpoint);
        println!("PUT {} with data: {}", url, data);
        
        thread::sleep(Duration::from_millis(120)); // Simulate network delay
        
        let response_body = r#"{"message": "Resource updated successfully"}"#;
        Ok(HttpResponse::new(200, response_body.to_string()))
    }
    
    /// Simulate HTTP DELETE request
    pub fn delete(&self, endpoint: &str) -> Result<HttpResponse, Box<dyn std::error::Error>> {
        let url = format!("{}{}", self.base_url, endpoint);
        println!("DELETE {}", url);
        
        thread::sleep(Duration::from_millis(80)); // Simulate network delay
        
        let response_body = r#"{"message": "Resource deleted successfully"}"#;
        Ok(HttpResponse::new(200, response_body.to_string()))
    }
}

/// Simple HTTP Server for handling API requests
pub struct ApiServer {
    port: u16,
    routes: Arc<Mutex<HashMap<String, Box<dyn Fn(&HttpRequest) -> HttpResponse + Send + Sync>>>>,
}

impl ApiServer {
    pub fn new(port: u16) -> Self {
        ApiServer {
            port,
            routes: Arc::new(Mutex::new(HashMap::new())),
        }
    }
    
    pub fn add_route<F>(&self, path: String, handler: F)
    where
        F: Fn(&HttpRequest) -> HttpResponse + Send + Sync + 'static,
    {
        let mut routes = self.routes.lock().unwrap();
        routes.insert(path, Box::new(handler));
    }
    
    pub fn start(&self) -> io::Result<()> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", self.port))?;
        println!("🚀 API Server listening on port {}", self.port);
        
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let routes = Arc::clone(&self.routes);
                    thread::spawn(move || {
                        if let Err(e) = Self::handle_connection(stream, routes) {
                            eprintln!("Error handling connection: {}", e);
                        }
                    });
                }
                Err(e) => {
                    eprintln!("Connection failed: {}", e);
                }
            }
        }
        
        Ok(())
    }
    
    fn handle_connection(
        mut stream: TcpStream,
        routes: Arc<Mutex<HashMap<String, Box<dyn Fn(&HttpRequest) -> HttpResponse + Send + Sync>>>>
    ) -> io::Result<()> {
        let mut buffer = [0; 1024];
        let bytes_read = stream.read(&mut buffer)?;
        
        let request_str = String::from_utf8_lossy(&buffer[..bytes_read]);
        
        let response = match HttpRequest::parse(&request_str) {
            Ok(request) => {
                let routes_guard = routes.lock().unwrap();
                
                // Find matching route
                if let Some(handler) = routes_guard.get(&request.path) {
                    handler(&request)
                } else {
                    HttpResponse::new(404, r#"{"error": "Route not found"}"#.to_string())
                }
            }
            Err(_) => {
                HttpResponse::new(400, r#"{"error": "Bad request"}"#.to_string())
            }
        };
        
        stream.write_all(response.to_http_string().as_bytes())?;
        stream.flush()?;
        
        Ok(())
    }
}

/// WebSocket-like real-time communication handler
pub struct WebSocketConnection {
    id: String,
    is_connected: bool,
}

impl WebSocketConnection {
    pub fn new(id: String) -> Self {
        WebSocketConnection {
            id,
            is_connected: true,
        }
    }
    
    pub fn send_message(&self, message: &str) -> Result<(), &'static str> {
        if !self.is_connected {
            return Err("Connection closed");
        }
        
        println!("WebSocket [{}] sending: {}", self.id, message);
        thread::sleep(Duration::from_millis(10)); // Simulate network delay
        Ok(())
    }
    
    pub fn close(&mut self) {
        self.is_connected = false;
        println!("WebSocket [{}] connection closed", self.id);
    }
}

/// Database Connection Interface
pub trait DatabaseConnection {
    fn connect(&self, connection_string: &str) -> Result<(), Box<dyn std::error::Error>>;
    fn execute_query(&self, query: &str) -> Result<Vec<HashMap<String, String>>, Box<dyn std::error::Error>>;
    fn insert(&self, table: &str, data: &HashMap<String, String>) -> Result<u64, Box<dyn std::error::Error>>;
    fn update(&self, table: &str, data: &HashMap<String, String>, condition: &str) -> Result<u64, Box<dyn std::error::Error>>;
    fn delete(&self, table: &str, condition: &str) -> Result<u64, Box<dyn std::error::Error>>;
}

/// Mock Database Implementation
pub struct MockDatabase {
    connected: bool,
    tables: HashMap<String, Vec<HashMap<String, String>>>,
}

impl MockDatabase {
    pub fn new() -> Self {
        MockDatabase {
            connected: false,
            tables: HashMap::new(),
        }
    }
}

impl DatabaseConnection for MockDatabase {
    fn connect(&self, connection_string: &str) -> Result<(), Box<dyn std::error::Error>> {
        println!("Connecting to database: {}", connection_string);
        thread::sleep(Duration::from_millis(100)); // Simulate connection time
        println!("Database connected successfully");
        Ok(())
    }
    
    fn execute_query(&self, query: &str) -> Result<Vec<HashMap<String, String>>, Box<dyn std::error::Error>> {
        println!("Executing query: {}", query);
        
        // Simulate query results
        let mut results = Vec::new();
        let mut row = HashMap::new();
        row.insert("id".to_string(), "1".to_string());
        row.insert("name".to_string(), "Sample Data".to_string());
        results.push(row);
        
        Ok(results)
    }
    
    fn insert(&self, table: &str, data: &HashMap<String, String>) -> Result<u64, Box<dyn std::error::Error>> {
        println!("Inserting into {}: {:?}", table, data);
        Ok(1) // Simulate affected rows
    }
    
    fn update(&self, table: &str, data: &HashMap<String, String>, condition: &str) -> Result<u64, Box<dyn std::error::Error>> {
        println!("Updating {} set {:?} where {}", table, data, condition);
        Ok(1) // Simulate affected rows
    }
    
    fn delete(&self, table: &str, condition: &str) -> Result<u64, Box<dyn std::error::Error>> {
        println!("Deleting from {} where {}", table, condition);
        Ok(1) // Simulate affected rows
    }
}

/// Message Queue for asynchronous communication
pub struct MessageQueue {
    messages: Arc<Mutex<Vec<String>>>,
}

impl MessageQueue {
    pub fn new() -> Self {
        MessageQueue {
            messages: Arc::new(Mutex::new(Vec::new())),
        }
    }
    
    pub fn publish(&self, message: String) {
        let mut messages = self.messages.lock().unwrap();
        messages.push(message.clone());
        println!("📨 Message published: {}", message);
    }
    
    pub fn consume(&self) -> Option<String> {
        let mut messages = self.messages.lock().unwrap();
        if let Some(message) = messages.pop() {
            println!("📬 Message consumed: {}", message);
            Some(message)
        } else {
            None
        }
    }
    
    pub fn size(&self) -> usize {
        self.messages.lock().unwrap().len()
    }
}

/// Service Registry for microservices discovery
pub struct ServiceRegistry {
    services: Arc<Mutex<HashMap<String, ServiceInfo>>>,
}

#[derive(Clone, Debug)]
pub struct ServiceInfo {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub health_check_url: String,
    pub version: String,
}

impl ServiceRegistry {
    pub fn new() -> Self {
        ServiceRegistry {
            services: Arc::new(Mutex::new(HashMap::new())),
        }
    }
    
    pub fn register_service(&self, service: ServiceInfo) {
        let mut services = self.services.lock().unwrap();
        services.insert(service.name.clone(), service.clone());
        println!("✅ Service registered: {} at {}:{}", service.name, service.host, service.port);
    }
    
    pub fn discover_service(&self, name: &str) -> Option<ServiceInfo> {
        let services = self.services.lock().unwrap();
        services.get(name).cloned()
    }
    
    pub fn unregister_service(&self, name: &str) {
        let mut services = self.services.lock().unwrap();
        if services.remove(name).is_some() {
            println!("❌ Service unregistered: {}", name);
        }
    }
    
    pub fn list_services(&self) -> Vec<ServiceInfo> {
        let services = self.services.lock().unwrap();
        services.values().cloned().collect()
    }
}

/// OAuth2 Authentication Handler
pub struct OAuth2Handler {
    client_id: String,
    client_secret: String,
    tokens: Arc<Mutex<HashMap<String, String>>>,
}

impl OAuth2Handler {
    pub fn new(client_id: String, client_secret: String) -> Self {
        OAuth2Handler {
            client_id,
            client_secret,
            tokens: Arc::new(Mutex::new(HashMap::new())),
        }
    }
    
    pub fn authenticate(&self, username: &str, password: &str) -> Result<String, &'static str> {
        // Simulate OAuth2 authentication
        if username == "admin" && password == "password" {
            let token = format!("token_{}_{}", username, chrono::Utc::now().timestamp());
            let mut tokens = self.tokens.lock().unwrap();
            tokens.insert(username.to_string(), token.clone());
            println!("🔐 User {} authenticated successfully", username);
            Ok(token)
        } else {
            Err("Invalid credentials")
        }
    }
    
    pub fn validate_token(&self, token: &str) -> bool {
        let tokens = self.tokens.lock().unwrap();
        tokens.values().any(|t| t == token)
    }
    
    pub fn revoke_token(&self, username: &str) {
        let mut tokens = self.tokens.lock().unwrap();
        if tokens.remove(username).is_some() {
            println!("🔓 Token revoked for user: {}", username);
        }
    }
}

/// API Gateway for routing requests to multiple services
pub struct ApiGateway {
    routes: HashMap<String, String>,
    rate_limiter: HashMap<String, (u32, std::time::Instant)>,
    rate_limit: u32,
}

impl ApiGateway {
    pub fn new(rate_limit: u32) -> Self {
        ApiGateway {
            routes: HashMap::new(),
            rate_limiter: HashMap::new(),
            rate_limit,
        }
    }
    
    pub fn add_route(&mut self, path: String, service_url: String) {
        println!("🛣️  Route added: {} -> {}", path, service_url);
        self.routes.insert(path, service_url);
    }
    
    pub fn handle_request(&mut self, client_ip: &str, path: &str) -> Result<String, &'static str> {
        // Rate limiting
        if !self.check_rate_limit(client_ip) {
            return Err("Rate limit exceeded");
        }
        
        // Route resolution
        if let Some(service_url) = self.routes.get(path) {
            println!("🔀 Routing {} to {}", path, service_url);
            Ok(format!("Forwarded to {}", service_url))
        } else {
            Err("Route not found")
        }
    }
    
    fn check_rate_limit(&mut self, client_ip: &str) -> bool {
        let now = std::time::Instant::now();
        
        match self.rate_limiter.get_mut(client_ip) {
            Some((count, last_reset)) => {
                if now.duration_since(*last_reset).as_secs() >= 60 {
                    *count = 1;
                    *last_reset = now;
                    true
                } else if *count < self.rate_limit {
                    *count += 1;
                    true
                } else {
                    false
                }
            }
            None => {
                self.rate_limiter.insert(client_ip.to_string(), (1, now));
                true
            }
        }
    }
}

/// Utility functions
fn base64_encode(input: &str) -> String {
    // Simple base64 encoding simulation
    format!("encoded_{}", input)
}

/// Mock chrono module for timestamp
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

/// Main demonstration function
fn main() {
    println!("🌐 API Integration and Service Communication Framework");
    println!("=====================================================");
    
    // Example 1: HTTP API Client
    println!("\n1. 📡 HTTP API Client Example");
    let mut client = ApiClient::new("https://api.example.com".to_string());
    client.set_auth_bearer("your-api-token".to_string());
    
    match client.get("/users") {
        Ok(response) => {
            println!("Response: {} - {}", response.status_code, response.body);
        }
        Err(e) => println!("Error: {}", e),
    }
    
    // POST request example
    let user_data = r#"{"name": "Jane Doe", "email": "jane@example.com"}"#;
    match client.post("/users", user_data) {
        Ok(response) => {
            println!("Create user response: {} - {}", response.status_code, response.body);
        }
        Err(e) => println!("Error: {}", e),
    }
    
    // Example 2: Database Integration
    println!("\n2. 🗄️  Database Integration Example");
    let db = MockDatabase::new();
    
    if let Err(e) = db.connect("postgresql://localhost:5432/mydb") {
        println!("Database connection failed: {}", e);
    }
    
    match db.execute_query("SELECT * FROM users") {
        Ok(results) => {
            println!("Query results: {:?}", results);
        }
        Err(e) => println!("Query error: {}", e),
    }
    
    // Example 3: Message Queue
    println!("\n3. 📨 Message Queue Example");
    let mq = MessageQueue::new();
    
    mq.publish("User registration event".to_string());
    mq.publish("Order placed event".to_string());
    
    while let Some(message) = mq.consume() {
        println!("Processing message: {}", message);
    }
    
    // Example 4: Service Registry
    println!("\n4. 🏢 Service Registry Example");
    let registry = ServiceRegistry::new();
    
    let user_service = ServiceInfo {
        name: "user-service".to_string(),
        host: "localhost".to_string(),
        port: 8001,
        health_check_url: "/health".to_string(),
        version: "1.0.0".to_string(),
    };
    
    let order_service = ServiceInfo {
        name: "order-service".to_string(),
        host: "localhost".to_string(),
        port: 8002,
        health_check_url: "/health".to_string(),
        version: "1.2.0".to_string(),
    };
    
    registry.register_service(user_service);
    registry.register_service(order_service);
    
    if let Some(service) = registry.discover_service("user-service") {
        println!("Found service: {} at {}:{}", service.name, service.host, service.port);
    }
    
    // Example 5: OAuth2 Authentication
    println!("\n5. 🔐 OAuth2 Authentication Example");
    let oauth = OAuth2Handler::new("client123".to_string(), "secret456".to_string());
    
    match oauth.authenticate("admin", "password") {
        Ok(token) => {
            println!("Authentication successful. Token: {}", token);
            
            if oauth.validate_token(&token) {
                println!("Token is valid");
            }
            
            oauth.revoke_token("admin");
        }
        Err(e) => println!("Authentication failed: {}", e),
    }
    
    // Example 6: API Gateway
    println!("\n6. 🛣️  API Gateway Example");
    let mut gateway = ApiGateway::new(100); // 100 requests per minute
    
    gateway.add_route("/api/users".to_string(), "http://user-service:8001".to_string());
    gateway.add_route("/api/orders".to_string(), "http://order-service:8002".to_string());
    
    match gateway.handle_request("192.168.1.100", "/api/users") {
        Ok(response) => println!("Gateway response: {}", response),
        Err(e) => println!("Gateway error: {}", e),
    }
    
    // Example 7: WebSocket Connection
    println!("\n7. 🔌 WebSocket Real-time Communication Example");
    let mut ws = WebSocketConnection::new("client-123".to_string());
    
    if let Err(e) = ws.send_message("Hello from client!") {
        println!("WebSocket error: {}", e);
    }
    
    ws.close();
    
    // Example 8: Start API Server (in separate thread)
    println!("\n8. 🚀 Starting API Server Example");
    let server = ApiServer::new(8080);
    
    // Add routes
    server.add_route("/api/health".to_string(), |_req| {
        HttpResponse::new(200, r#"{"status": "healthy"}"#.to_string())
    });
    
    server.add_route("/api/version".to_string(), |_req| {
        HttpResponse::new(200, r#"{"version": "1.0.0", "build": "2024-10-02"}"#.to_string())
    });
    
    println!("API Server would start on port 8080 (commented out to avoid blocking)");
    // server.start().unwrap(); // Uncomment to actually start the server
    
    println!("\n✅ All API integration examples completed successfully!");
    println!("\n🎯 Features demonstrated:");
    println!("   • REST API client with authentication");
    println!("   • HTTP server with routing");
    println!("   • Database connectivity and operations");
    println!("   • Message queue for async communication");
    println!("   • Service discovery and registration");
    println!("   • OAuth2 authentication and authorization");
    println!("   • API gateway with rate limiting");
    println!("   • WebSocket real-time communication");
    println!("   • Cross-service data exchange");
    println!("   • Integration without direct user interaction");
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_http_request_parsing() {
        let request_str = "GET /api/users HTTP/1.1\r\nHost: example.com\r\nAuthorization: Bearer token123\r\n\r\n";
        let request = HttpRequest::parse(request_str).unwrap();
        
        assert_eq!(request.method, HttpMethod::GET);
        assert_eq!(request.path, "/api/users");
        assert_eq!(request.headers.get("Host"), Some(&"example.com".to_string()));
    }
    
    #[test]
    fn test_api_client() {
        let client = ApiClient::new("https://api.test.com".to_string());
        let response = client.get("/users").unwrap();
        assert_eq!(response.status_code, 200);
    }
    
    #[test]
    fn test_message_queue() {
        let mq = MessageQueue::new();
        mq.publish("test message".to_string());
        
        assert_eq!(mq.size(), 1);
        
        let message = mq.consume().unwrap();
        assert_eq!(message, "test message");
        assert_eq!(mq.size(), 0);
    }
    
    #[test]
    fn test_service_registry() {
        let registry = ServiceRegistry::new();
        let service = ServiceInfo {
            name: "test-service".to_string(),
            host: "localhost".to_string(),
            port: 8080,
            health_check_url: "/health".to_string(),
            version: "1.0.0".to_string(),
        };
        
        registry.register_service(service.clone());
        
        let discovered = registry.discover_service("test-service").unwrap();
        assert_eq!(discovered.name, "test-service");
        assert_eq!(discovered.port, 8080);
    }
    
    #[test]
    fn test_oauth2_handler() {
        let oauth = OAuth2Handler::new("client".to_string(), "secret".to_string());
        
        let token = oauth.authenticate("admin", "password").unwrap();
        assert!(oauth.validate_token(&token));
        
        oauth.revoke_token("admin");
        assert!(!oauth.validate_token(&token));
    }
    
    #[test]
    fn test_api_gateway() {
        let mut gateway = ApiGateway::new(5);
        gateway.add_route("/api/test".to_string(), "http://test-service".to_string());
        
        let response = gateway.handle_request("127.0.0.1", "/api/test").unwrap();
        assert!(response.contains("test-service"));
    }
}