import json
def order(n): return {"customer":"Ada Lovelace","items":[{"sku":1000+i,"name":f"Wireless Keyboard Model {i}","qty":i%5+1,"price_cents":1999+i*137} for i in range(n)]}
for n in (5,50): open(f"order{n}.json","w").write(json.dumps(order(n),separators=(",",":")))
open("edge.json","w").write(json.dumps({"customer":"Şule \"Q\" \n é 🚀","items":[{"sku":1,"name":"a\\b/c\t","qty":0,"price_cents":5}]}))
open("empty.json","w").write('{"customer":"x","items":[]}')
