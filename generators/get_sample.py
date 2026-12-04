import requests
import base64
r = requests.get("https://api.github.com/repos/dashboard-tw/SampleCode/contents/rust/src/main.rs?ref=main")
# print(r.status_code, r.json())
data = r.json()
print(base64.b64decode(data["content"]).decode("utf-8"))