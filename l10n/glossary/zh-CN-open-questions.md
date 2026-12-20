# zh-CN open questions

For a native Simplified Chinese reviewer (Mainland China). Each item names the choice made, the alternative and why it is not settled. Nothing here is marked reviewed; every entry stays `draft = "machine"`.

## Terminology

1. **标签页 vs 选项卡 for "tab" (260 uses).** Chosen 标签页: Konsole, GNOME Terminal, FileZilla, the VS Code browser tab and Apple Terminal use it. Windows Terminal and the VS Code editor use 选项卡 (63 and 233 occurrences in the files read), and the Microsoft style guide family prefers it. The reader of this tool uses both worlds. Which is more natural for Windows-first admins?
2. **密码短语 vs 口令 vs 通行短语 for "passphrase" (21 uses).** Chosen 密码短语 (VS Code, Bitwarden, Microsoft Learn). The draft had 口令, which is common in Chinese security writing and in Mainland standards, but reads as "password" to many users. Microsoft Learn also uses 通行短语.
3. **机密 for "secret" (18 uses).** Remmina uses 机密 and Apple says 机密信息. The draft's 密文 means ciphertext and was wrong. FileZilla's "Secret Access Key" is 秘密访问密钥. Is 机密 too bureaucratic for an API token or password reference?
4. **密码库 vs 保险库 vs 保管库 for "vault" (4 uses).** Chosen 密码库 (Bitwarden). 1Password's own Chinese term could not be checked (no source found), and it is the likely reference for users. 保管库 (the draft) is rejected as it reads as storage warehouse.
5. **监听 vs 侦听 for "listen" (5 uses).** 监听 chosen (FileZilla, Konsole, Remmina). VS Code and Microsoft Learn use 侦听. Both are correct; the Microsoft Windows audience may expect 侦听.
6. **回滚 for "scrollback".** WT, Konsole and Apple's "限制回滚行数" support it. It collides with "rollback" (回滚 in release and database contexts, for example the Kubernetes page "自动化上线和回滚" opened for the website part). Alternative: 滚动历史 or 历史输出.
7. **复制 vs 拷贝 for "copy".** Microsoft, KDE and GNOME say 复制; Apple Terminal says 拷贝. 复制 chosen (button glossary). Duplicate (session) is also 复制会话 (Windows Terminal "复制标签页"). Is 创建副本 clearer for "Duplicate" in a menu that also has "Copy"?
8. **同步输入 for "multi-input" and 广播 for "Broadcast".** Both are drafts that were kept. I found no opened source that names the feature (no Xshell or MobaXterm Chinese UI was read). Alternative: 多窗格输入.
9. **保活 for "keep-alive".** Draft kept; FileZilla says 保持连接. 保活 is the usual operations word, but is short and jargon.
10. **金丝雀 for the "canary" stage of Run on N hosts.** Chinese engineers know 金丝雀发布 (canary release). Is 金丝雀 alone in a stage plate clear enough, or should it be 金丝雀主机?
11. **魔术包 for "magic packet".** Draft kept. Alternative: 唤醒包 or Magic Packet (Wake-on-LAN text is kept in English).
12. **keyboard-interactive stays English** (website never-translated rule). FileZilla translates it 键盘交互式. Keep English?
13. **登录代理 for the internal "sign-in broker".** Used where the app talks about one prompt per connection. Alternatives: 登录协调器, 身份验证代理. Is this concept visible to users enough to warrant a better word?
14. **"SSH 代理" for the ssh-agent** and 代理 for a proxy. Rejected: 代理 for both (ambiguous). Microsoft Learn uses ssh-agent without a Chinese word. Is "SSH 代理" understood, or is "ssh-agent" better kept in Latin?
15. **跳板机 for "jump host" and 堡垒机 for "bastion".** Both are standard operations words and appear in VS Code's ProxyJump strings (跳板机). No opened source uses 堡垒机; it appears only in two examples.
16. **Diffie-Hellman 组 for "1024-bit group"** (string 827; changed from 群, which is the algebra word). Is "组" used for DH groups in Chinese network documentation, or "模数组"? Microsoft pages use "Diffie-Hellman 组".
17. **没有自定义标签 for "None of your own"** (shows the count of the user's own environment labels in Settings; changed from 无自有, which had no clear meaning).
18. **计算机 vs 电脑.** Microsoft style guide says 计算机 for "computer", 电脑 for "PC". The plate "this PC" is 这台电脑. Is "此计算机" natural for "this computer" in running text, or would 此电脑 read better (Windows' own name)?
19. **账户 vs 账号 vs 帐户.** 账户 chosen (the written standard). "无需账户" for "No account".
20. **响铃 for the "Bell" plate** (draft 提示音; WT 铃声, GNOME 终端响铃).
21. **便携版 for "Portable"** (WT says 便携模式). 绿色版 is the slang of the Chinese software scene; not used.
22. **提示符 for "prompt"** is used only for the shell prompt; "prompt" meaning a question to the user is 提示.
23. **Resume: 继续 vs 恢复 vs 续传.** 继续 for recording ("继续录制") and the generic Resume button; no transfer-resume string exists in the catalog at the moment (续传 would be right there).

## Style

24. **你 and safety texts.** The register was changed from 您 to 你 (Microsoft style guide). Safety texts keep the meaning exactly, but the tone is less formal. A native check of the PROD, host key and overwrite warnings is advised before release.
25. **Full-width punctuation.** The repo check mandates full-width `，。：；？！（）` after a Han character. The Microsoft software convention is half-width `: ? ! ()` with a space. A native reader of Windows zh-CN UI may expect the Microsoft form. The repo's check decides now.
26. **Month names "1月" … "12月".** 12 warnings remain ("no space between Han and digits"). The numeral plus 月 is written without a space in Chinese; the check could exempt short month names.
27. **Quotes “ ”.** Used for UI labels. The Chinese Copywriting Guidelines (section 争议) suggest 「」 for Simplified Chinese too, but the repo bans them; curly quotes are used.
28. **Settings paths.** Written as “设置 > RDP/VNC 客户端” (quoted, with the source's separator). Some source strings use "›" or "→"; those are kept as in the source.
29. **Measure words.** "{n} 项" for generic items, "{n} 个会话", "{n} 台主机" for hosts; verified only by reading, not by a native reviewer.

## Not verified

30. **公证 for "notarized".** Apple's zh-CN security pages returned HTTP 429 and none of the opened pages contained the word. 公证 is the term Chinese Apple documentation uses (not verified here).
31. **Windows SmartScreen labels "更多信息" and "仍要运行"** (website glossary): not opened; check on a Chinese Windows system.
32. **许可证 vs 授权 vs 许可 for "licence".** Rust and Kubernetes footers use 授权 and 许可; the glossary chooses 许可证 (the document) and keeps Apache-2.0 in Latin.
33. **替代品 vs 替代方案 for "alternative".** No opened source decides it.

## Where the website glossary disagrees with the app now (website must follow)

The old rule in the other website glossaries ("the app's own UI labels stay English because the app interface is in English") does not hold for zh-CN: the app is translated. The new `website/i18n/glossary.zh-CN.md` says UI labels use exactly the app's zh-CN strings. Points where the site and the app must agree:

- **会话** (session), **标签页** (tab), **窗格** (pane), **主机** (host), **主机密钥** (host key), **指纹** (fingerprint), **密码库** (vault), **机密** (secret), **密码短语** (passphrase), **凭据** (credential), **跳板机** (jump host), **隧道** (tunnel), **首选项** (preferences) vs **设置** (settings), **SSH 代理** (agent), **回滚缓冲区** (scrollback), **同步输入** (multi-input), **粘贴保护** (paste guard), **身份栏** (identity strip), **命令面板** (command palette), **片段** (snippets). The site glossary lists them with the same words.
- **Environment tags** PROD, STG, LAB stay in Latin in both.
- **Menu paths and labels on the site** (“文件 > 导入 MobaXterm 会话”, “在 N 台主机上运行”) follow the app's strings, not the English label with a gloss.
- If the reviewer changes any term in the app glossary (items 1 to 23), the website glossary table must change in the same commit; the two files use the same chosen word for every term that appears in both.
