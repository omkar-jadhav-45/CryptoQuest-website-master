use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write, BufReader, BufWriter};
use std::thread;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Instant;
use std::ptr;

/// High-Performance System Programming Examples in Rust
/// Demonstrates memory safety, zero-cost abstractions, and system-level operations

/// Example 1: Zero-cost abstractions with iterators
/// Rust's iterators compile to the same assembly as hand-written loops
pub fn high_performance_data_processing(data: &[i32]) -> Vec<i32> {
    data.iter()
        .filter(|&&x| x > 0)
        .map(|&x| x * 2)
        .collect()
}

/// Example 2: Memory-safe file operations with proper error handling
pub fn safe_file_operations(filename: &str) -> io::Result<String> {
    let mut file = File::open(filename)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

/// Example 3: Efficient buffered I/O operations
pub fn efficient_file_copy(source: &str, destination: &str) -> io::Result<u64> {
    let source_file = File::open(source)?;
    
    let dest_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(destination)?;

    let mut reader = BufReader::new(source_file);
    let mut writer = BufWriter::new(dest_file);
    
    let mut buffer = [0; 8192]; // 8KB buffer for optimal performance
    let mut total_bytes = 0;

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        writer.write_all(&buffer[..bytes_read])?;
        total_bytes += bytes_read as u64;
    }

    writer.flush()?;
    Ok(total_bytes)
}

/// Example 4: Thread-safe concurrent data structure
pub struct ThreadSafeCounter {
    count: Arc<Mutex<i32>>,
}

impl ThreadSafeCounter {
    pub fn new() -> Self {
        ThreadSafeCounter {
            count: Arc::new(Mutex::new(0)),
        }
    }

    pub fn increment(&self) {
        let mut count = self.count.lock().unwrap();
        *count += 1;
    }

    pub fn get(&self) -> i32 {
        *self.count.lock().unwrap()
    }
}

/// Example 5: High-performance concurrent processing with channels
pub fn parallel_processing(data: Vec<i32>, num_threads: usize) -> Vec<i32> {
    let (tx, rx) = mpsc::channel();
    let chunk_size = (data.len() + num_threads - 1) / num_threads;
    
    let mut handles = vec![];
    
    for chunk in data.chunks(chunk_size) {
        let tx = tx.clone();
        let chunk = chunk.to_vec();
        
        let handle = thread::spawn(move || {
            let processed: Vec<i32> = chunk
                .iter()
                .map(|&x| x * x) // Example: square each number
                .collect();
            tx.send(processed).unwrap();
        });
        
        handles.push(handle);
    }
    
    drop(tx); // Close the sender
    
    let mut results = Vec::new();
    for received in rx {
        results.extend(received);
    }
    
    // Wait for all threads to complete
    for handle in handles {
        handle.join().unwrap();
    }
    
    results
}

/// Example 6: Memory-efficient data structure with custom allocation
pub struct MemoryPool<T> {
    pool: Vec<Option<T>>,
    free_indices: Vec<usize>,
}

impl<T> MemoryPool<T> {
    pub fn new(capacity: usize) -> Self {
        let mut pool = Vec::with_capacity(capacity);
        let mut free_indices = Vec::with_capacity(capacity);
        
        for i in 0..capacity {
            pool.push(None);
            free_indices.push(i);
        }
        
        MemoryPool { pool, free_indices }
    }
    
    pub fn allocate(&mut self, item: T) -> Option<usize> {
        if let Some(index) = self.free_indices.pop() {
            self.pool[index] = Some(item);
            Some(index)
        } else {
            None
        }
    }
    
    pub fn deallocate(&mut self, index: usize) -> Option<T> {
        if index < self.pool.len() && self.pool[index].is_some() {
            let item = self.pool[index].take();
            self.free_indices.push(index);
            item
        } else {
            None
        }
    }
}

/// Example 7: RAII (Resource Acquisition Is Initialization) pattern
pub struct FileGuard {
    file: Option<File>,
    filename: String,
}

impl FileGuard {
    pub fn new(filename: &str) -> io::Result<Self> {
        let file = File::create(filename)?;
        Ok(FileGuard {
            file: Some(file),
            filename: filename.to_string(),
        })
    }
    
    pub fn write(&mut self, data: &[u8]) -> io::Result<()> {
        if let Some(ref mut file) = self.file {
            file.write_all(data)?;
            file.flush()?;
        }
        Ok(())
    }
}

impl Drop for FileGuard {
    fn drop(&mut self) {
        if let Some(file) = self.file.take() {
            drop(file); // Explicitly close the file
            println!("File {} has been safely closed", self.filename);
        }
    }
}

/// Example 8: Cache-friendly data structure for high performance
#[derive(Clone)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub struct ParticleSystem {
    // Structure of Arrays (SoA) for better cache locality
    positions_x: Vec<f32>,
    positions_y: Vec<f32>,
    positions_z: Vec<f32>,
    velocities_x: Vec<f32>,
    velocities_y: Vec<f32>,
    velocities_z: Vec<f32>,
}

impl ParticleSystem {
    pub fn new(capacity: usize) -> Self {
        ParticleSystem {
            positions_x: Vec::with_capacity(capacity),
            positions_y: Vec::with_capacity(capacity),
            positions_z: Vec::with_capacity(capacity),
            velocities_x: Vec::with_capacity(capacity),
            velocities_y: Vec::with_capacity(capacity),
            velocities_z: Vec::with_capacity(capacity),
        }
    }
    
    pub fn add_particle(&mut self, pos: Vec3, vel: Vec3) {
        self.positions_x.push(pos.x);
        self.positions_y.push(pos.y);
        self.positions_z.push(pos.z);
        self.velocities_x.push(vel.x);
        self.velocities_y.push(vel.y);
        self.velocities_z.push(vel.z);
    }
    
    pub fn update(&mut self, dt: f32) {
        // SIMD-friendly operations due to memory layout
        for i in 0..self.positions_x.len() {
            self.positions_x[i] += self.velocities_x[i] * dt;
            self.positions_y[i] += self.velocities_y[i] * dt;
            self.positions_z[i] += self.velocities_z[i] * dt;
        }
    }
}

/// Example 9: Benchmark utilities for performance measurement
pub fn benchmark_function<F, R>(name: &str, mut f: F) -> R
where
    F: FnMut() -> R,
{
    let start = Instant::now();
    let result = f();
    let duration = start.elapsed();
    println!("{}: {:?}", name, duration);
    result
}

/// Example 10: Unsafe Rust for ultimate performance (when necessary)
pub unsafe fn fast_memory_copy(src: *const u8, dst: *mut u8, len: usize) {
    // This is equivalent to memcpy but demonstrates unsafe Rust
    // In practice, you'd use ptr::copy_nonoverlapping
    ptr::copy_nonoverlapping(src, dst, len);
}

/// Example 11: Lock-free programming with atomic operations
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct LockFreeCounter {
    count: AtomicUsize,
}

impl LockFreeCounter {
    pub fn new() -> Self {
        LockFreeCounter {
            count: AtomicUsize::new(0),
        }
    }
    
    pub fn increment(&self) -> usize {
        self.count.fetch_add(1, Ordering::SeqCst)
    }
    
    pub fn get(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }
}

/// Example 12: Custom allocator interface (simplified)
pub trait Allocator {
    unsafe fn allocate(&self, size: usize, align: usize) -> *mut u8;
    unsafe fn deallocate(&self, ptr: *mut u8, size: usize, align: usize);
}

/// Main function demonstrating various system programming concepts
fn main() {
    println!("Rust System Programming Examples");
    println!("================================");
    
    // Example 1: High-performance data processing
    let data = vec![1, -2, 3, -4, 5, 6, -7, 8, 9, -10];
    let processed = high_performance_data_processing(&data);
    println!("Processed data: {:?}", processed);
    
    // Example 2: Thread-safe counter
    let counter = ThreadSafeCounter::new();
    let counter_clone = Arc::new(counter);
    
    let mut handles = vec![];
    for _ in 0..10 {
        let counter = counter_clone.clone();
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                counter.increment();
            }
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    println!("Final counter value: {}", counter_clone.get());
    
    // Example 3: Parallel processing
    let large_data: Vec<i32> = (1..=1000).collect();
    let result = benchmark_function("Parallel processing", || {
        parallel_processing(large_data.clone(), 4)
    });
    println!("Processed {} items in parallel", result.len());
    
    // Example 4: Memory pool demonstration
    let mut pool: MemoryPool<String> = MemoryPool::new(10);
    let index = pool.allocate("Hello, World!".to_string()).unwrap();
    println!("Allocated item at index: {}", index);
    
    let item = pool.deallocate(index).unwrap();
    println!("Deallocated item: {}", item);
    
    // Example 5: RAII file guard
    {
        let mut guard = FileGuard::new("test_output.txt").unwrap();
        guard.write(b"Hello from Rust!").unwrap();
        // File automatically closed when guard goes out of scope
    }
    
    // Example 6: Particle system
    let mut particles = ParticleSystem::new(1000);
    particles.add_particle(
        Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        Vec3 { x: 1.0, y: 1.0, z: 1.0 }
    );
    particles.update(0.016); // 60 FPS
    
    // Example 7: Lock-free counter
    let lf_counter = LockFreeCounter::new();
    println!("Lock-free counter: {}", lf_counter.increment());
    
    println!("\nAll examples completed successfully!");
    println!("Memory safety: ✓");
    println!("Zero-cost abstractions: ✓");
    println!("High performance: ✓");
    println!("System-level control: ✓");
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_data_processing() {
        let data = vec![1, -2, 3, -4, 5];
        let result = high_performance_data_processing(&data);
        assert_eq!(result, vec![2, 6, 10]);
    }
    
    #[test]
    fn test_thread_safe_counter() {
        let counter = ThreadSafeCounter::new();
        counter.increment();
        counter.increment();
        assert_eq!(counter.get(), 2);
    }
    
    #[test]
    fn test_memory_pool() {
        let mut pool: MemoryPool<i32> = MemoryPool::new(5);
        let index = pool.allocate(42).unwrap();
        let value = pool.deallocate(index).unwrap();
        assert_eq!(value, 42);
    }
    
    #[test]
    fn test_lock_free_counter() {
        let counter = LockFreeCounter::new();
        assert_eq!(counter.increment(), 0);
        assert_eq!(counter.get(), 1);
    }
}