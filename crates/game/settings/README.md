# mota_settings · 本塔设定

- title.txt 是 Player 的窗口名称。修改后重新构建。
- project.txt 用于区分录像所属的工程。只改显示名称时保留原值。
- src/undo.rs 设置可撤回的交互种类、步数和战败自动撤回。

角色行动方式在 ../database/characters/src/party.rs，开局地图在 ../maps/src/catalog.rs。玩家本机设置由各程序的 config 管理。
