#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, String, symbol_short};

// Campaign structure to store project details
#[contracttype]
#[derive(Clone)]
pub struct Campaign {
    pub campaign_id: u64,
    pub creator: Address,
    pub title: String,
    pub description: String,
    pub goal_amount: u64,
    pub raised_amount: u64,
    pub deadline: u64,
    pub is_active: bool,
    pub milestone_released: bool,
}

// Mapping campaign ID to Campaign data
#[contracttype]
pub enum CampaignBook {
    Campaign(u64)
}

// Counter for campaign IDs
const CAMPAIGN_COUNT: Symbol = symbol_short!("C_COUNT");

#[contract]
pub struct CrowdfundingContract;

#[contractimpl]
impl CrowdfundingContract {
    
    // Create a new crowdfunding campaig
    pub fn create_campaign(
        env: Env,
        creator: Address,
        title: String,
        description: String,
        goal_amount: u64,
        duration_days: u64
    ) -> u64 {
        creator.require_auth();
        
        let mut campaign_count: u64 = env.storage().instance().get(&CAMPAIGN_COUNT).unwrap_or(0);
        campaign_count += 1;
        
        let current_time = env.ledger().timestamp();
        let deadline = current_time + (duration_days * 86400); // Convert days to seconds
        
        let campaign = Campaign {
            campaign_id: campaign_count,
            creator: creator.clone(),
            title,
            description,
            goal_amount,
            raised_amount: 0,
            deadline,
            is_active: true,
            milestone_released: false,
        };
        
        env.storage().instance().set(&CampaignBook::Campaign(campaign_count), &campaign);
        env.storage().instance().set(&CAMPAIGN_COUNT, &campaign_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Campaign Created with ID: {}", campaign_count);
        campaign_count
    }
    
    // Contribute funds to a campaign
    pub fn contribute(env: Env, campaign_id: u64, contributor: Address, amount: u64) {
        contributor.require_auth();
        
        let mut campaign = Self::view_campaign(env.clone(), campaign_id);
        let current_time = env.ledger().timestamp();
        
        if !campaign.is_active {
            log!(&env, "Campaign is not active");
            panic!("Campaign is not active!");
        }
        
        if current_time > campaign.deadline {
            log!(&env, "Campaign deadline has passed");
            panic!("Campaign deadline has passed!");
        }
        
        campaign.raised_amount += amount;
        
        env.storage().instance().set(&CampaignBook::Campaign(campaign_id), &campaign);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Contributed {} to Campaign ID: {}", amount, campaign_id);
    }
    
    // Release milestone funds to campaign creator
    pub fn release_milestone(env: Env, campaign_id: u64, admin: Address) {
        admin.require_auth();
        
        let mut campaign = Self::view_campaign(env.clone(), campaign_id);
        
        if campaign.milestone_released {
            log!(&env, "Milestone already released");
            panic!("Milestone already released!");
        }
        
        if campaign.raised_amount < campaign.goal_amount {
            log!(&env, "Goal not reached yet");
            panic!("Goal not reached yet!");
        }
        
        campaign.milestone_released = true;
        campaign.is_active = false;
        
        env.storage().instance().set(&CampaignBook::Campaign(campaign_id), &campaign);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Milestone released for Campaign ID: {}", campaign_id);
    }
    
    // View campaign details
    pub fn view_campaign(env: Env, campaign_id: u64) -> Campaign {
        let key = CampaignBook::Campaign(campaign_id);
        
        env.storage().instance().get(&key).unwrap_or(Campaign {
            campaign_id: 0,
            creator: Address::from_string(&String::from_str(&env, "NOT_FOUND")),
            title: String::from_str(&env, "Not_Found"),
            description: String::from_str(&env, "Not_Found"),
            goal_amount: 0,
            raised_amount: 0,
            deadline: 0,
            is_active: false,
            milestone_released: false,
        })
    }
}
