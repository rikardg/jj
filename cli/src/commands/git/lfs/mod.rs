// Copyright 2025 The Jujutsu Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

mod track;
mod untrack;

use clap::Subcommand;
use jj_lib::config::ConfigFile;

use self::track::GitLfsTrackArgs;
use self::track::cmd_git_lfs_track;
use self::untrack::GitLfsUntrackArgs;
use self::untrack::cmd_git_lfs_untrack;
use crate::cli_util::CommandHelper;
use crate::command_error::CommandError;
use crate::command_error::user_error;
use crate::command_error::user_error_with_message;
use crate::ui::Ui;

/// Manage Git LFS tracking patterns
///
/// These commands modify `.gitattributes` to control which files are
/// stored using Git LFS.
#[derive(Subcommand, Clone, Debug)]
pub enum LfsCommand {
    Track(GitLfsTrackArgs),
    Untrack(GitLfsUntrackArgs),
}

pub async fn cmd_git_lfs(
    ui: &mut Ui,
    command: &CommandHelper,
    subcommand: &LfsCommand,
) -> Result<(), CommandError> {
    match subcommand {
        LfsCommand::Track(args) => cmd_git_lfs_track(ui, command, args).await,
        LfsCommand::Untrack(args) => cmd_git_lfs_untrack(ui, command, args).await,
    }
}

/// Loads the repo config file that `jj config set --repo` would edit.
fn repo_config_file(ui: &Ui, command: &CommandHelper) -> Result<ConfigFile, CommandError> {
    command
        .config_env()
        .repo_config_files(ui, command.raw_config())?
        .into_iter()
        .next()
        .ok_or_else(|| user_error("No repo config path found to edit"))
}

/// Sets `git.lfs = true` in the repo config unless it already sets `git.lfs`.
///
/// An explicit value (including `false`) is left alone.
fn ensure_lfs_enabled(ui: &Ui, command: &CommandHelper) -> Result<(), CommandError> {
    let mut file = repo_config_file(ui, command)?;
    if matches!(file.layer().look_up_item(["git", "lfs"]), Ok(Some(_))) {
        return Ok(());
    }
    file.set_value(["git", "lfs"], true)
        .map_err(|err| user_error_with_message("Failed to set git.lfs", err))?;
    file.save()?;
    Ok(())
}

/// Removes `git.lfs = true` from the repo config (as set by
/// [`ensure_lfs_enabled`]). Any other value is left alone.
fn disable_lfs(ui: &Ui, command: &CommandHelper) -> Result<(), CommandError> {
    let mut file = repo_config_file(ui, command)?;
    let is_enabled = matches!(
        file.layer().look_up_item(["git", "lfs"]),
        Ok(Some(item)) if item.as_bool() == Some(true)
    );
    if !is_enabled {
        return Ok(());
    }
    file.delete_value(["git", "lfs"])
        .map_err(|err| user_error_with_message("Failed to unset git.lfs", err))?;
    file.save()?;
    Ok(())
}
