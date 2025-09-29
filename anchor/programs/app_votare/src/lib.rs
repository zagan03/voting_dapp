use anchor_lang::prelude::*;

declare_id!("AeZEXBdHzm3qyEKqFA4nWiVUzvP7jkkqMKbXfaEupVj1");

pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;

#[program]
pub mod app_votare {
    use super::*; 

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = 0;

        let registrations = &mut ctx.accounts.counter;
        registrations.count = 0;

        Ok(())
    }

    pub fn create_poll(
        ctx: Context <CreatePoll>,
        description: String, 
        start: u64,
        end: u64
        ) -> Result<()> {
            if start >= end {
                return Err(ErrorCode::DateInvalid.into());
            }
        let counter = &mut ctx.accounts.counter;
        counter.count += 1;

        let poll = &mut ctx.accounts.poll;

        poll.id = counter.count;
        poll.description = description;
        poll.start = start;
        poll.end = end;
        poll.candidates = 0;

        Ok(())
    }
    pub fn register_candidate(
        ctx: Context <RegisterCandidate>,
        poll_id: u64,
        name: String,
        ) -> Result<()> {    
        let poll = &mut ctx.accounts.poll;
        if poll.id != poll_id {
            return Err(ErrorCode::PollNotFound.into());
        }
        let candidate = &mut ctx.accounts.candidate;
        if candidate.has_registered {
            return Err(ErrorCode::CandidateAlreadyRegistered.into());
        }
        
        let registrations = &mut ctx.accounts.registrations;
        registrations.count += 1;

        candidate.cid = registrations.count;
        candidate.poll_id = poll_id;
        candidate.name = name;
        candidate.has_registered = true;

        Ok(())
}

     pub fn vote(
        ctx: Context <VoteCandidate>,
        poll_id: u64,
        cid: u64,
        ) -> Result<()> {
            let voter = &mut ctx.accounts.voter;
            let candidate = &mut ctx.accounts.candidate;
            let poll = &mut ctx.accounts.poll;

         if !candidate.has_registered || candidate.poll_id != poll_id {
                return Err(ErrorCode::CandidateNotFound.into());
            }
        if voter.has_voted {
            return Err(ErrorCode::VoterAlreadyVoted.into());
        }
        
        let current_time = Clock::get()?.unix_timestamp as u64;
        if current_time < poll.start || current_time > poll.end {
            return Err(ErrorCode::PollNotActive.into());
        }

        voter.poll_id = poll_id;
        voter.cid = cid;
        voter.has_voted = true;
        candidate.votes += 1;
        Ok(())
        }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + 8,
        seeds = [b"counter"],
        bump
    )]
    pub counter: Account<'info, Counter>,
        #[account(
        init,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + 8,
        seeds = [b"registrations"],
        bump
    )]
    pub registrations: Account<'info, Registrations>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Counter {
    pub count: u64,
}
#[account]
pub struct Registrations {
    pub count: u64,
}
#[derive(Accounts)]
pub struct CreatePoll<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + Poll::INIT_SPACE,
        seeds = [(counter.count + 1).to_le_bytes().as_ref()],
        bump
    )]

    pub poll: Account<'info, Poll>,

        #[account(
        mut,
        seeds = [b"counter"],
        bump
    )]
    pub counter: Account<'info, Counter>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Poll {
    pub id: u64,
    #[max_len(300)]
    pub description: String,
    pub start: u64,
    pub end: u64,
    pub candidates: u64,
}

#[derive(Accounts)]
#[instruction(poll_id: u64)]
pub struct RegisterCandidate<'info> { 
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [poll_id.to_le_bytes().as_ref()],
        bump
    )]

    pub poll: Account<'info, Poll>,

    #[account(
        init,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + Candidate::INIT_SPACE,
        seeds = [poll_id.to_le_bytes().as_ref(),
            (registrations.count + 1).to_le_bytes().as_ref()],
        bump
    )]
    
    pub candidate: Account <'info, Candidate>,

        #[account(
        mut,
        seeds = [b"registrations"],
        bump
    )]
    pub registrations: Account<'info, Registrations>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Candidate {
    pub cid: u64,
    pub poll_id: u64,
    #[max_len(32)]
    pub name: String,
    pub votes: u64,
    pub has_registered: bool,
}


#[derive(Accounts)]
#[instruction(poll_id: u64, cid: u64)]
pub struct VoteCandidate<'info> {
     #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [poll_id.to_le_bytes().as_ref()],
        bump
    )]

    pub poll: Account<'info, Poll>,

    #[account(
        mut,
        seeds = 
        [poll_id.to_le_bytes().as_ref(),
        cid.to_le_bytes().as_ref()],
        bump
    )]
    
    pub candidate: Account <'info, Candidate>,

    #[account(
        init,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + 25,
        seeds = [
        b"voter",
        poll_id.to_le_bytes().as_ref(),
        user.key().as_ref()
        ], // this seed prevents double voting
        bump
    )]
    
    pub voter: Account <'info, Voter>,

        #[account(
        mut,
        seeds = [b"registrations"],
        bump
    )]
    pub registrations: Account<'info, Registrations>,
    pub system_program: Program<'info, System>,
}

#[account] 
pub struct Voter {
    pub cid: u64,
    pub poll_id: u64,
    pub has_voted: bool,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Start date cannot be greater than the End Date.")]
    DateInvalid,
    #[msg("The Poll does not exist.")]
    PollNotFound,
    #[msg("The Candidate is already registered for this pool.")]
    CandidateAlreadyRegistered,
    #[msg("Candidate is not in the pool.")]
    CandidateNotFound,
    #[msg("You cannot vote twice.")]
    VoterAlreadyVoted,
    #[msg("Poll is not active.")]
    PollNotActive
}  
    