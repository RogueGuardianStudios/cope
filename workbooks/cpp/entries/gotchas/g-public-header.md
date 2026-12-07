# Is it safe to change this header?

Headers are interface. A change to a public header can break code outside the project; check what is installed or exported (install rules, exported targets, the public include folder) before changing it. In a library others link against, keep changes ABI-safe (std-abi).
