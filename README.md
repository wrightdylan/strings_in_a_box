# Strings in a Box 

The problem was introduced by Grant of 3Blue1Brown in this [video](https://www.youtube.com/shorts/ZHXt0-_gSj4). From a box containing 50 strings, randomly pick two ends and tie them together. If both ends of the same string are picked, tying the ends forms a loop. How many loops on average do you end up with?

## Solution

This is a classic example of a harmonic series, given by:

$\frac{1}{1} + \frac{1}{3} + \frac{1}{5} + \frac{1}{7} + \dots = \sum\limits_{n=1}^{\infty} \frac{1}{2n-1}$

which works out to be around 2.93777484847491 when n = 50, but what is the fun in that? We can do this programmatically with a Monte Carlo simulation instead.

## License

This project is released under the GNU GPL-3.0 license. Check out the [LICENSE](LICENSE) file for more information.