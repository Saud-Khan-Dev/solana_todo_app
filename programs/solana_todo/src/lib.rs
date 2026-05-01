pub mod error;
use anchor_lang::prelude::*;

declare_id!("61LYSmVyM5YwFsMJzfUrTgBbfCrBC4QCQEDYFg2YzM3M");

#[program]
pub mod solana_todo {
    use super::*;

    pub fn setup_todo(ctx: Context<SetupTodoList>) -> Result<()> {
        let my_list =&mut ctx.accounts.todo_list;
        my_list.owner=ctx.accounts.user.key();
        Ok(())
    }

    pub fn addTask(ctx: Context<AddTask>,content:String)->Result<()>{
        let my_list = &mut ctx.accounts.todo_list;
        let new_task = TodoItem {
            content: content,
            is_done: false,
        };

        my_list.tasks.push(new_task); // Push to the Rust Vector

        Ok(())
    }
}

#[derive(Accounts)]
pub struct SetupTodoList<'info> {
    #[account(
     init,
     payer=user,
     space =8 + 32 + 4 + (10 * 100),
     seeds = [b"my_list",user.key().as_ref()],
     bump  
    )]
    pub  todo_list:Account<'info,TodoList>,
  
    #[account(
        mut
    )]
    pub  user:Signer<'info>,
    pub  system_program:Program<'info,System>
}

#[derive(Accounts)]
pub struct AddTask<'info> {
    #[account(
        mut, // We are modifying the array, so it must be mutable
        seeds = [b"my_list", user.key().as_ref()], // Find the file with this exact label
        bump
    )]
    pub todo_list: Account<'info, TodoList>,
    pub user: Signer<'info>, 
}
#[account]
pub struct TodoList {
    pub owner: Pubkey,        // 32 bytes: The wallet address of the owner
    pub tasks: Vec<TodoItem>, // A dynamic list of tasks
}

// This is just a standard Rust struct to define a task
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct TodoItem {
    pub content: String,
    pub is_done: bool,
}
