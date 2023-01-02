# The *neuraldk* Height Field Rendering Engine

## Introduction

I wrote my first heightfield engine in ~~1996~~ the days of x2ftp.oulu.fi.
I used Chris Egerter's heightfield tutorial as a basis for mine, but written 
using the DJGPP compiler, with portions of my "Petal" graphics library, and 
Martynas Kunigelis's keyboard interrupt routines, which I wrapped in a simple 
C++ class.

It was always my intent to look into ways to advance the engine with additional 
features such as:
  * Configurable water-table depth
  * Environmental effects (eg. fog)
  * More degrees of movement (some amount of rotation in the x and z axis would be nice)
  * Possibly also use an additional inverted heightmap for clouds
  * Single moveable flood light (sun) point of light + shadows
  * Inclusions/caves/etc

This repo is a basis for those experimentations.

## Rust

I chose to write this engine in Rust for several reasons; Noteably:

  * It's fast
  * It's robust
  * It's safe

But also just because it's new and cool to me.  It's the language I always 
wanted to build myself -- something with the power of C/C++, but without the 
ability to so easily shoot yourself in the foot.

## Elevation Data

Currently PCX files are used for colour and elevation data, but this is temporary, 
and was simply kept/ported port from my original engine.

The intent is to expand this to use either my own custom generated elevation data, 
or some of the global DEM (digital elevation map) data that can be found online.

## Why?

It's a valid question; most landscape engines use a grid of textured polygons to 
render the landscape, which then benefits from any 3D acceleration available on the 
system.

To my knowledge, there aren't any hardware acceleration mechanisms that would 
aide in rendering heightfields.  It is, therefore, rendered entirely in software.

So why write a rendering engine using a technology that's otherwise seemed to have 
been abandoned in favor of 3d accelerated solutions?  I have no real good answer; 
it just interests me.  And with CPU speeds and counts rising, there's more resources 
available for a software-only renderer anyway, so why not see what it can do?

It's not clear to me whether such a landscape rendering could eventually cooperate with 
3d acceleration hardware; the software would need to somehow provide an indication 
to the accelerater as to what it has already drawn on the screen (such as via updating 
a z-buffer, if one is used).