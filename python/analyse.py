import matplotlib.pyplot as plt
import numpy as np
import json

def main():
    file_path = "/home/batonka/Mephi/radmir/gas_2D/"
    file_name = 'exemple.ndjson'
    path = file_path + file_name
    metadata, simdata_list = read_ndjson(path)
    print(metadata["type"])
    print(metadata["dx"])
    print(metadata["num_particles"])

def read_ndjson(path):
    with open(path, 'r') as r_file:
        lines = r_file.readlines()
    metadata = json.loads(lines[0])
    simdata_list = [json.loads(line) for line in lines[1:]]
    return metadata, simdata_list

def concentration(metadata, simdata_list):
    ...

if __name__ == "__main__":
    main()