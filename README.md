Fixed a global poke counter that is shared across all clients, which can increase by +1 by typing "poke", or decreased by -1 by typing "unpoke". To view the total pokes, type "poked".
I also increased the limited size limit to 255 characters, and made it dynamically change so you don't send a ton of empty characters with each message for no reason.

To run, just go into the server folder and type cargo run, and then do the same in the client folder. It's a little hard using all of the windows on the same device/screen.