
CXX = g++
CXXFLAGS = -std=c++20 -Wall -Wextra -pedantic
TARGET = wordsearch-api

ifeq ($(OS),Windows_NT)
TARGET := $(TARGET).exe
LIBS = -pthread -lws2_32
else
LIBS = -pthread
endif

.PHONY: all build clean run

all: run

build: $(TARGET)

$(TARGET): Api.cpp generator.cpp wordsearch.h
	$(CXX) $(CXXFLAGS) Api.cpp generator.cpp -o $(TARGET) $(LIBS)

run: build
	powershell -NoProfile -Command "Start-Process powershell -ArgumentList '-NoExit', '-Command', 'Set-Location frontend; npm run server'"
	powershell -NoProfile -Command "Start-Process powershell -ArgumentList '-NoExit', '-Command', 'Set-Location frontend; npm run dev'"

clean:
	rm -f $(TARGET)
