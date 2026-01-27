// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/token/ERC721/extensions/ERC721URIStorage.sol";
import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/security/ReentrancyGuard.sol";

contract DefenderGame is ERC721URIStorage, Ownable, ReentrancyGuard {
    
    struct HighScore {
        address player;
        uint256 score;
        uint256 timestamp;
        string playerName;
    }
    
    struct GameSession {
        address player;
        uint256 startTime;
        bool active;
    }
    
    mapping(uint256 => HighScore) public highScores;
    mapping(address => GameSession) public gameSessions;
    mapping(string => bool) private playerNameExists;
    
    uint256 public highScoreCount;
    uint256 public constant MAX_HIGH_SCORES = 100;
    uint256 public constant NFT_REWARD_THRESHOLD = 1000;
    
    event ScoreSubmitted(address indexed player, uint256 score, uint256 timestamp);
    event NFTMinted(address indexed player, uint256 tokenId, uint256 score);
    event GameStarted(address indexed player, uint256 startTime);
    
    constructor() ERC721("Defender High Score", "DEFENDER") {}
    
    function startGame(string memory playerName) external {
        require(!gameSessions[msg.sender].active, "Game already in progress");
        require(bytes(playerName).length > 0, "Player name cannot be empty");
        require(!playerNameExists[playerName], "Player name already taken");
        
        playerNameExists[playerName] = true;
        gameSessions[msg.sender] = GameSession({
            player: msg.sender,
            startTime: block.timestamp,
            active: true
        });
        
        emit GameStarted(msg.sender, block.timestamp);
    }
    
    function submitScore(uint256 score) external nonReentrant {
        require(gameSessions[msg.sender].active, "No active game session");
        require(score > 0, "Score must be greater than 0");
        
        gameSessions[msg.sender].active = false;
        
        highScoreCount++;
        highScores[highScoreCount] = HighScore({
            player: msg.sender,
            score: score,
            timestamp: block.timestamp,
            playerName: "" // Will be set separately
        });
        
        if (score >= NFT_REWARD_THRESHOLD) {
            uint256 tokenId = highScoreCount;
            _safeMint(msg.sender, tokenId);
            
            string memory tokenURI = generateTokenURI(score, msg.sender);
            _setTokenURI(tokenId, tokenURI);
            
            emit NFTMinted(msg.sender, tokenId, score);
        }
        
        emit ScoreSubmitted(msg.sender, score, block.timestamp);
    }
    
    function getHighScores(uint256 limit) external view returns (HighScore[] memory) {
        uint256 returnCount = limit > highScoreCount ? highScoreCount : limit;
        HighScore[] memory scores = new HighScore[](returnCount);
        
        for (uint256 i = 1; i <= returnCount; i++) {
            scores[i - 1] = highScores[i];
        }
        
        return scores;
    }
    
    function getPlayerRank(address player) external view returns (uint256) {
        for (uint256 i = 1; i <= highScoreCount; i++) {
            if (highScores[i].player == player) {
                return i;
            }
        }
        return 0;
    }
    
    function generateTokenURI(uint256 score, address player) internal pure returns (string memory) {
        return string(abi.encodePacked(
            "data:application/json;base64,",
            base64Encode(
                abi.encodePacked(
                    '{"name":"Defender Champion #',
                    uint2str(score),
                    '","description":"Achieved a score of ',
                    uint2str(score),
                    ' in Defender Ethereum","attributes":[{"trait_type":"Score","value":',
                    uint2str(score),
                    '}],"image":"https://gateway.pinata.cloud/ipfs/QmPlaceholder"}'
                )
            )
        ));
    }
    
    function base64Encode(bytes memory data) internal pure returns (string memory) {
        // Simplified base64 encoding - in production, use a library
        return "base64-encoded-placeholder";
    }
    
    function uint2str(uint256 _i) internal pure returns (string memory) {
        if (_i == 0) {
            return "0";
        }
        uint256 j = _i;
        uint256 len;
        while (j != 0) {
            len++;
            j /= 10;
        }
        bytes memory bstr = new bytes(len);
        uint256 k = len;
        while (_i != 0) {
            k = k - 1;
            uint8 temp = (48 + uint8(_i - _i / 10 * 10));
            bytes1 b1 = bytes1(temp);
            bstr[k] = b1;
            _i /= 10;
        }
        return string(bstr);
    }
    
    function withdraw() external onlyOwner {
        payable(owner()).transfer(address(this).balance);
    }
    
    function supportsInterface(bytes4 interfaceId) public view virtual override(ERC721URIStorage) returns (bool) {
        return super.supportsInterface(interfaceId);
    }
}