import os
import pickle
import requests

def handler(data, url):
    print("got", data)
    obj = pickle.loads(data)
    os.system("echo " + url)
    return requests.get(url, verify=False)
