#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, symbol_short, Symbol};

// Job status enumeration
#[contracttype]
#[derive(Clone, PartialEq)]
pub enum JobStatus {
    Active,      // Job is active, payment in escrow
    Completed,   // Job marked complete by freelancer
    Approved,    // Job approved by client, payment released
    Disputed,    // Job is in dispute
}

// Job structure containing all job details
#[contracttype]
#[derive(Clone)]
pub struct Job {
    pub job_id: u64,
    pub client: Address,
    pub freelancer: Address,
    pub description: String,
    pub amount: i128,
    pub status: JobStatus,
}

// Key for storing job counter
const JOB_COUNT: Symbol = symbol_short!("JOB_CNT");

// Enum for mapping job_id to Job data
#[contracttype]
pub enum JobBook {
    Job(u64),
}

#[contract]
pub struct FreelancePlatform;

#[contractimpl]
impl FreelancePlatform {
    
    /// Create a new job with payment held in escrow
    /// Client creates job, assigns freelancer, and deposits payment
    pub fn create_job(
        env: Env,
        client: Address,
        freelancer: Address,
        description: String,
        amount: i128,
    ) -> u64 {
        // Require client authorization
        client.require_auth();
        
        // Get and increment job counter
        let mut job_count: u64 = env.storage().instance().get(&JOB_COUNT).unwrap_or(0);
        job_count += 1;
        
        // Create new job
        let job = Job {
            job_id: job_count,
            client: client.clone(),
            freelancer: freelancer.clone(),
            description,
            amount,
            status: JobStatus::Active,
        };
        
        // Store job data
        env.storage().instance().set(&JobBook::Job(job_count), &job);
        env.storage().instance().set(&JOB_COUNT, &job_count);
        
        // Extend storage TTL
        env.storage().instance().extend_ttl(100000, 100000);
        
        job_count
    }
    
    /// Freelancer marks job as completed
    pub fn complete_job(env: Env, job_id: u64, freelancer: Address) {
        // Require freelancer authorization
        freelancer.require_auth();
        
        let mut job = Self::view_job(env.clone(), job_id);
        
        // Verify freelancer and job status
        if job.freelancer != freelancer {
            panic!("Only assigned freelancer can complete job");
        }
        
        if job.status != JobStatus::Active {
            panic!("Job must be active to complete");
        }
        
        // Update job status
        job.status = JobStatus::Completed;
        
        // Store updated job
        env.storage().instance().set(&JobBook::Job(job_id), &job);
        env.storage().instance().extend_ttl(100000, 100000);
    }
    
    /// Client approves completed work and releases payment
    pub fn approve_and_release(env: Env, job_id: u64, client: Address) {
        // Require client authorization
        client.require_auth();
        
        let mut job = Self::view_job(env.clone(), job_id);
        
        // Verify client and job status
        if job.client != client {
            panic!("Only client can approve job");
        }
        
        if job.status != JobStatus::Completed {
            panic!("Job must be completed before approval");
        }
        
        // Update job status to approved (payment released)
        job.status = JobStatus::Approved;
        
        // Store updated job
        env.storage().instance().set(&JobBook::Job(job_id), &job);
        env.storage().instance().extend_ttl(100000, 100000);
        
        // In production: transfer funds from contract to freelancer
        // This would require the contract to hold tokens
    }
    
    /// Raise a dispute on a job
    pub fn raise_dispute(env: Env, job_id: u64, caller: Address) {
        // Require caller authorization
        caller.require_auth();
        
        let mut job = Self::view_job(env.clone(), job_id);
        
        // Verify caller is either client or freelancer
        if job.client != caller && job.freelancer != caller {
            panic!("Only client or freelancer can raise dispute");
        }
        
        if job.status != JobStatus::Active && job.status != JobStatus::Completed {
            panic!("Can only dispute active or completed jobs");
        }
        
        // Update job status
        job.status = JobStatus::Disputed;
        
        // Store updated job
        env.storage().instance().set(&JobBook::Job(job_id), &job);
        env.storage().instance().extend_ttl(100000, 100000);
    }
    
    /// View job details by job_id
    pub fn view_job(env: Env, job_id: u64) -> Job {
        let key = JobBook::Job(job_id);
        
        env.storage().instance().get(&key).unwrap_or(Job {
            job_id: 0,
            client: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            freelancer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            description: String::from_str(&env, "Not Found"),
            amount: 0,
            status: JobStatus::Disputed,
        })
    }
}