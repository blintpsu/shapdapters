Brian Linton
Shapdapters
Rust Programming Fall 2026 final project

Description
---
This is a generative art program.  The idea is that a shape is generated, modified in a series of steps, and then cumulatively assembled with other shapes that have been generated.  In this case, for a specified number of rounds:

1.  The system generates one of four basic shapes (a circle, a square, a vertical rectangle, or a horizontal rectangle) in a power-of-two tile size.  
2.  Then shape is modified in distinct steps, in this program:
    a.  It's doubled in size.
    b.  A random 25% of it is removed. 
    c.  It's colored with a random rainbow color (ROYGBIV).
3.  The shape is then assembled by randomly placing the new and modified shape next to an existing shape.  Any enclosled gap in the cumulative shape is filled in with another random rainbow color.

The end result is displayed on the screen in a window.

Usage
---
You can build and run by just going to the root folder and typing cargo run.  There are defaults that will run for 25 rounds with a 16x16 tile size.  You can optionally run via cargo run number_of_rounds tile_size.  So, for example, cargo run 100 8 will run 100 rounds with an 8x8 tile.  I do not recommend high numbers for either as the program slows down a lot.  Tests can also be run via cargo test at the project's root folder.  

Adding the release tag (cargo run --release) is highly recommended as debug mode can be painfully slow.

Testing
---
Testing is mostly running with various combination of rounds and tile sizes.  I've stress tested up to 1000 rounds (at pixel size 8).  I have put in some basic unit test as well but not many, useful unit tests proved difficult to implement.

Example
---
A screenshot of running "cargo run 50 16" is at the root folder of the project called shapdapterscreen.jpg.  Another screenshot with the default run happens to look like a a bit like a fish (with rotating and a bit of imagination): shapdapterfish.jpg.

Project Retro
---
What Worked:  

The images look pretty good and I have seen some cool combinations.  So as far as a functioning program that fit the theme, it works.  

What didn't work:  

I ran into several issues along the way:

- The program is currently slow.  It works but it needs an efficieny pass badly.  Release mode does help and the slowness isn't that noticable in release mode at a reasonable number of rounds and a reasonable tile size.
- I tried to select a random value from an enum (which I wanted to use for shapes) but I kept running into problems so I switched to consts.
- I needed to rewrite to flood fill algorithm to avoid recursion because of stack overflows.
- The circle generation works but isn't the most optimal circle.  It looks pretty good in the end product though.
- Useful unit tests proved difficult to implement.
- I left the tests in main though a lot of the code was spread in modules.  Not sure what optimal would have been.

Lessons Learned:

This is my first term for my graduate degree having not been in school in decades.  I was using a lot of AI prior to starting school again and  I underestimated the amount of work purely manual coding is.  I also underestimated the differences between Rust and C++/Java/C# etc...  

Result Analysis
---
I like the programs output but, at this stage, that's about it.  Improvements to be made:

-  I want to be able to dynamically load different generators, shape assemblers, and "shapdapters"
-  Code needs an efficiency pass and refactoring badly.
-  I want to output the result to a file.
-  I want the user to be able to scroll around the screen if necessary (right now if you make a shape too big it can't render the whole thing.)
-  More error checking needs to be added.
-  I had a lot of trouble getting a number of the warnings to go away and keep the code working.  I chose code working.

Acknowledgments
---
Comments in the code mark which parts of the code were taken/heavily adapted from other sources.  To note them below:

1.  The Pixels Crate: https://crates.io/crates/pixels - was used to display the image to the screen.  (As far as I can tell, many dependencies come from this)
2.  Most of the display code is from a pixels crate example: https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs. with a few modifications to work in the program.
3.  Some error and formatting code was taken and or adapted from Bart Massey's Chomp library skeleton (https://github.com/pdx-cs-rust/hw-chomp-skeleton).  Other error code was taken and/or adapted from the pixels crate example cited above ( https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs).
4.  For the circle algorithm I mostly converted the C code from: https://groups.csail.mit.edu/graphics/classes/6.837/F98/Lecture6/circle.html. On this page https://groups.csail.mit.edu/graphics/classes/6.837/F98/Lecture6/ they credit Hearn & Baker, pp 97-101 (Study) which I believe is from their Computer Graphics book but I do not have a copy.
5.  I got an empty struct implementation from: https://stackoverflow.com/questions/71239203/when-to-use-impl-on-an-empty-struct (Answer given by a user named Locke and edited by a user named William Pursell)
6.  Got a sqrt implementation from stack overflow user named Dave Vogt edited by a user named trent (https://stackoverflow.com/questions/25165627/how-do-i-use-stdnumsqrt-to-compute-the-square-root-of-a-number).
7.  I got a basic Rust module structure from reddit https://www.reddit.com/r/rust/comments/4lgb2o/comment/d3n57nh/ from a user named u/happyPugMonkey.

Algorithms/formula I looked up and wrote the code for:

1.  I looked up a flood fill algorithm here:  https://leetcode.com/problems/flood-fill/description/, though I wrote the code from the description.
2.  Formula to convert an integer into it's RGB color components taken from https://math.stackexchange.com/questions/1635999/ algorithm-to-convert-integer-to-3-variables-rgb - (answer given by a user named terrygarcia)

I tried to use minimal AI assistance.  I used Google's automatic AI responses to get the hex values for color codes and noted it.  Given how in-my-face google's AI responses are it's possible (though I don't believe so) that I mistakenly took some other algorithmic assistance from them.  If so I did not mark it down and it was not intentional.

Licensing
---
Any of my code is MIT licensed (https://mit-license.org/). I can only guarantee the license applies to my code (text below).   For external code, to the best of my judgment and knowledge, at this time of this writing I was in license compliance when it came to using external crates and adapting external code.   The links provided above should, as long as they are valid, have up-to-date license information.

Copyright © 2026 Brian Linton

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
