# এই zip কোথায় আপলোড করবেন

⚠️ এটা আগের দুটো zip-এর মতো `SA4C-TOOLS` রিপোতে না — এটা যাবে
**`SA4C-Hacking-Lab/SA4C-PACKAGES`** রিপোর রুটে।

## কী বদলেছে
`.github/workflows/suite-packages.yml`-এর "Publish to the apt repository" ধাপে
`gh release view "$TAG"` কল দুটো `gh api "repos/$GH_REPO/releases/tags/$TAG"`
দিয়ে বদলানো হয়েছে। `gh release view` রিলিজ দেখাতে প্রতিটা asset-এর জন্য আলাদা
API call করে (আপনার রিলিজে এখন কয়েকশো asset আছে), যার যেকোনো একটাতে
মাঝেমধ্যে GitHub সার্ভার থেকে HTTP 500 আসছিল। `gh api` সরাসরি একটামাত্র API
call-এ পুরো তথ্য আনে, তাই এই সমস্যা এড়িয়ে যাবে। বাকি সব লাইন অপরিবর্তিত।

## ধাপ
1. GitHub-এ `SA4C-Hacking-Lab/SA4C-PACKAGES` রিপোর রুটে যান
2. **Add file → Upload files**
3. এই zip extract করে ভেতরের `.github` ফোল্ডারটা drag করে দিন, যাতে পাথ মিলে
   গিয়ে পুরোনো `.github/workflows/suite-packages.yml`-এর জায়গায় এই নতুনটা বসে
4. Commit করুন
5. Actions → **"Build SA4C tool suite packages"** → **Run workflow**

সফল হলে ফোনে:
    sa update
    sa install sa4c-netscan
    sa install sa4c-osint
