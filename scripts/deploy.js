const { ethers } = require("hardhat");

async function main() {
  console.log("Deploying DefenderGame contract...");
  
  const DefenderGame = await ethers.getContractFactory("DefenderGame");
  const defenderGame = await DefenderGame.deploy();
  
  await defenderGame.deployed();
  
  console.log("DefenderGame deployed to:", defenderGame.address);
  console.log("Update this address in your Rust application!");
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });