# WordSearch
Building a wordsearch in two different languages to compare the differences of languages.

Requirements:
C++ compiler supporting C++20
Node.js and npm

Build:
g++ -std=c++20 -Wall -Wextra -pedantic api.cpp generator.cpp -o wordsearch-api.exe

Install frontend dependencies:
cd frontend
npm install

running the application:
Start the API server:
npm run server

Start the front end:
npm run dev