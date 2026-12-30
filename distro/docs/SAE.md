# SAE — SA Editor (`sae` / `sa edit`)

টার্মিনালের জন্য নিজস্ব কোড এডিটর (Rust, একটাই ছোট বাইনারি)। nano-র সহজতা, vim-এর গতি নয়, বরং VS Code-এর পরিচিত শর্টকাট।

## ফিচার
- **প্রতিটা লাইনের নম্বর** (absolute / relative / off), বর্তমান লাইন হাইলাইট, মাঝখানে লাইনের নম্বর স্পষ্ট
- **Syntax highlighting:** Rust, Python, JS/TS, C/C++, Java, Kotlin, Go, Shell, Make, JSON, TOML, YAML, Markdown, HTML/XML, CSS, SQL
- **৫টি থিম** (sa-dark, sa-light, nord, monokai, solarized-dark) + নিজের থিম (`~/.config/sae/themes/*.theme`)
- **Command palette** (`Ctrl+K`), fuzzy quick-open (`Ctrl+P`), project search (`Alt+G`, `rg` থাকলে সেটা ব্যবহার করে)
- **Live Run/Preview পেন** (`F6` একবার চালায়/রিফ্রেশ করে; `Ctrl+Alt+L` দিলে **লাইভ মোড অন** হয়ে যায় — এরপর আর কিছু চাপতে হয় না, টাইপ করতে করতে একটু থামলেই (typing-এ বিরতি পড়লেই) নিজে থেকেই আবার চলে; লেখা অর্ধেক থাকলে এরর দেখাবে, শেষ হলেই ঠিকঠাক আউটপুট): বর্তমান ফাইলের ভাষার জন্য উপযুক্ত ইন্টারপ্রেটার (Python, JS, TypeScript, Go, Bash — যেটা টার্মিনালে সত্যিই ইনস্টল করা আছে) চালিয়ে আউটপুট **সরাসরি পাশের একটা স্প্লিট প্যানে, লাইভ** দেখায় (`run_shell`-এর মতো আলাদা বাফারে নয়)। চালানোর আগে আনসেভড এডিট থাকলে নিজে থেকেই সেভ করে নেয়। ইন্টারপ্রেটার না থাকলে স্পষ্ট করে বলে দেয় কী নেই। HTML/CSS-এর জন্য sae নিজে ব্রাউজার না হওয়ায় আসল রেন্ডার দেখাতে পারে না — তার বদলে ফাইলের ফোল্ডারে একটা ছোট static ফাইল-সার্ভার চালিয়ে URL দেখায় (লাইভ মোডে সার্ভার বারবার রিস্টার্ট না করে শুধু ফাইল সেভ করতে থাকে, যাতে ব্রাউজার রিফ্রেশ করলেই সবশেষ অবস্থা দেখা যায়), সেটা ফোনের ব্রাউজারে খুলে দেখতে হয়। প্যানটা **রিসাইজ** (`Ctrl+Alt+←/→`, বা বর্ডার টেনে মাউস/টাচে), **বাম/ডান পাশে সরানো** (`Ctrl+Alt+M`) আর **বন্ধ করা** (`Ctrl+Alt+W`) যায়।
- **একাধিক buffer + ট্যাব**, file explorer সাইডবার (`Ctrl+B`), মাউস/টাচ সাপোর্ট
- **Soft wrap** (ফোনের সরু স্ক্রিনে কাজের), indent guides, bracket matching, auto-close pairs, auto-indent
- Undo/redo (গ্রুপ করা), live find, replace all, smart-case, word completion (`Ctrl+N`)
- **Regex সার্চ ও রিপ্লেস** (`Alt+R` দিয়ে টগল; রিপ্লেসমেন্টে `$1`, `$2` ক্যাপচার গ্রুপ; ভুল regex দিলে এরর বার্তা, ক্র্যাশ নয়)
- **Multi-cursor:** `Ctrl+D` (পরের একই শব্দ যোগ), `Alt+L` (সব একই শব্দ), `Ctrl+Alt+↑/↓` (উপরে/নিচে কার্সর)। টাইপ, backspace, delete, enter, tab, paste, copy/cut ও তীর/home/end/শব্দ-চলন সব কার্সরে একসঙ্গে চলে
- Move/duplicate/delete/join/sort lines, comment toggle (`Ctrl+/` বা `Alt+/`), multi-line indent/dedent
- **Git gutter** (যোগ/পরিবর্তন/মোছা লাইনের দাগ) + status bar-এ branch
- `.editorconfig` সাপোর্ট, CRLF/LF সংরক্ষণ, atomic save, disk-এ ফাইল বদলালে অটো-reload / সতর্কতা
- সিস্টেম clipboard (Termux:API থাকলে সেটা, নইলে OSC52), `F5` দিয়ে shell কমান্ড চালিয়ে আউটপুট বাফারে
- সম্পূর্ণ কাস্টমাইজযোগ্য কী-বাইন্ডিং ও সেটিংস: `sae --init-config`, তারপর `~/.config/sae/sae.conf`

## দরকারি কী (সব বদলানো যায়)
| কাজ | কী |
|---|---|
| সেভ / বন্ধ / কুইট | Ctrl+S / Ctrl+W / Ctrl+Q |
| কমান্ড প্যালেট | Ctrl+K (বা F1, Alt+P) |
| ফাইল খোঁজা | Ctrl+P |
| ফাইন্ড / রিপ্লেস / লাইনে যাও | Ctrl+F / Ctrl+R / Ctrl+G |
| সাইডবার | Ctrl+B |
| কমেন্ট টগল | Ctrl+/ (বা Alt+/) |
| পরের একই শব্দে কার্সর / সব একই শব্দে | Ctrl+D / Alt+L |
| কার্সর উপরে-নিচে যোগ | Ctrl+Alt+↑ / Ctrl+Alt+↓ |
| Regex মোড টগল | Alt+R |
| লাইন সরাও / ডুপ্লিকেট / মোছো | Alt+↑↓ / Alt+D / Ctrl+E |
| বাফার বদল | Alt+←→ , Alt+1…9 |
| Preview চালাও/রিফ্রেশ করো (একবার) | F6 |
| লাইভ Preview অন/অফ (টাইপ করতে করতেই চলবে) | Ctrl+Alt+L |
| Preview রিসাইজ / সরাও / বন্ধ | Ctrl+Alt+←→ / Ctrl+Alt+M / Ctrl+Alt+W |

ফোনের কীবোর্ডে Ctrl/Alt নেই: Termux-স্টাইল extra-keys সারির `CTRL`/`ALT` ব্যবহার করুন, অথবা শুধু প্যালেট (`F1`/ট্যাপ করে) থেকে সব কমান্ড চালান। `sae --keys` পুরো তালিকা দেখায়।

## এখনো নেই (সৎ তালিকা)
code folding, LSP/autocomplete popup (শুধু word-completion), minimap, integrated শেল (F5/run_shell আছে, কিন্তু সেটা one-shot কমান্ড, ইন্টারেক্টিভ শেল না)। Preview প্যানটা একটাই, একসাথে একাধিক প্যান বা আলাদা ফ্লোটিং উইন্ডোতে ছড়ানো যায় না — শুধু বাম/ডান পাশে সরানো ও ছোট-বড় করা যায়। Rust/C/C++/Java-র মতো compile-first ভাষার জন্য এখনো কোনো runner নেই (বিল্ড-স্টেপ দরকার বলে)। HTML/CSS প্রিভিউ আসল রেন্ডার না, শুধু একটা লোকাল সার্ভার + URL। Regex সার্চ লাইন-ভিত্তিক (একাধিক লাইন জুড়ে প্যাটার্ন চলে না), আর multi-cursor শুধু এক-লাইনের সিলেকশন ও উপরের তালিকার কমান্ডে কাজ করে; অন্য কমান্ড (যেমন কমেন্ট টগল) চালালে বাড়তি কার্সর মুছে যায়। Git gutter সেভ/খোলার সময় রিফ্রেশ হয়, টাইপ করতে করতে নয়।
