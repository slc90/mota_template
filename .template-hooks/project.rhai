// 只写入数据文件，标题里的引号、反斜杠等字符都按原文保留。
file::write("crates/game/settings/project.txt", variable::get("project-name") + "\n");
file::write("crates/game/settings/title.txt", variable::get("game_title") + "\n");
// 通过文件传递目录，避免把含空格或命令符的路径拼入 Windows 命令行。
if !variable::get("is_init") {
    file::write(".template-hooks/destination.txt", env::destination_directory);
}
system::command("pwsh", ["-NoProfile", "-NonInteractive", "-File", ".template-hooks/finish.ps1"]);
file::delete(".template-hooks");
