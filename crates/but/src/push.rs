use anyhow::{anyhow, Context, Result};
use but_api::commands::stack::{push_stack, PushStackParams};
use but_api::App;
use gitbutler_project::{ProjectId, get as get_project};
use gitbutler_stack::StackId;
use std::path::Path;
use std::str::FromStr;

pub fn handle_good_push(
    current_dir: &Path,
    json: bool,
    stack_id: &str,
    branch: &str,
    force: bool,
    skip_force_push_protection: bool,
    verbose: bool,
) -> Result<()> {
    // Find the project from the current directory
    let project = get_project_from_path(current_dir)
        .context("Failed to find GitButler project in current directory")?;

    if verbose && !json {
        println!("🔍 Found GitButler project: {}", project.title);
        println!("📁 Project path: {}", project.path.display());
        println!("📦 Stack ID: {}", stack_id);
        println!("🌿 Target branch: {}", branch);
        if force {
            println!("⚠️  Force push enabled");
        }
        if skip_force_push_protection {
            println!("⚠️  Skip force push protection enabled");
        }
        println!("🚀 Starting push operation...");
    }

    let stack_id = StackId::from_str(stack_id)
        .context("Invalid stack ID format")?;

    let app = App::new()?;
    
    let params = PushStackParams {
        project_id: project.id,
        stack_id,
        with_force: force,
        skip_force_push_protection,
        branch: branch.to_string(),
    };

    match push_stack(&app, params) {
        Ok(result) => {
            if json {
                println!("{}", serde_json::to_string_pretty(&result)?);
            } else if verbose {
                println!("✅ Push completed successfully!");
                
                // Show detailed results based on the PushResult structure
                match result {
                    but_api::gitbutler_branch_actions::internal::PushResult::Ok => {
                        println!("📤 All changes pushed successfully");
                    }
                    but_api::gitbutler_branch_actions::internal::PushResult::Rejected { .. } => {
                        println!("❌ Push was rejected by the remote");
                    }
                }
                
                println!("🎉 Push operation completed for stack '{}' to branch '{}'", stack_id, branch);
            } else {
                println!("Push completed successfully");
            }
            Ok(())
        }
        Err(e) => {
            if json {
                let error_json = serde_json::json!({
                    "error": e.to_string(),
                    "stack_id": stack_id.to_string(),
                    "branch": branch
                });
                println!("{}", serde_json::to_string_pretty(&error_json)?);
            } else if verbose {
                eprintln!("❌ Push failed!");
                eprintln!("📦 Stack ID: {}", stack_id);
                eprintln!("🌿 Target branch: {}", branch);
                eprintln!("💥 Error: {}", e);
                eprintln!("🔍 Root cause: {}", e.root_cause());
            } else {
                eprintln!("Push failed: {}", e);
            }
            Err(e.into())
        }
    }
}

fn get_project_from_path(path: &Path) -> Result<gitbutler_project::Project> {
    // Try to find a GitButler project by looking for .git/gitbutler directory
    let mut current = path.to_path_buf();
    
    loop {
        let gitbutler_dir = current.join(".git").join("gitbutler");
        if gitbutler_dir.exists() {
            // Try to load the project
            let projects = gitbutler_project::storage::projects()?;
            for project in projects {
                if project.path == current {
                    return Ok(project);
                }
            }
            return Err(anyhow!(
                "Found GitButler directory but no matching project in storage"
            ));
        }
        
        if !current.pop() {
            break;
        }
    }
    
    Err(anyhow!(
        "No GitButler project found in current directory or parent directories"
    ))
}