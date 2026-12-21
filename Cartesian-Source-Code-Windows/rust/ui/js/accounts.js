// Where accounts are kept: a Firebase project. While apiKey and project are empty, sign-in is switched off and progress stays
// on the computer. README.md says how to fill this in. None of these values is a password: Firebase web keys are meant to be
// public, and what protects each save is firestore.rules. Never put a Gemini key here.
'use strict';
const ACCOUNTS = {
  apiKey: 'AIzaSyDi9dgrZWLfH8EucweHnWDH3u-Lw27L-NA',        // Firebase: Project settings, Web API key
  project: 'asymptote-d960c',       // Firebase: Project ID
  googleId: '957983766363-vsh6tfdnr2d05cnpdasrdnbm0bo95mrf.apps.googleusercontent.com',      // Google Cloud: OAuth client of type "Desktop app", for the Windows version
  googleSecret: '',  // that client's secret, which Google does not treat as confidential for desktop apps
  googleWebId: '957983766363-91fkr9glvnubv758g6ln43i45sgjj788.apps.googleusercontent.com',   // OAuth client of type "Web application", for the web version when it is on a website
  discordId: ED.fm ? '1584489122574110752' : '1584140756833280083',     // Discord: Application ID from discord.com/developers, for "what I'm doing" in the Windows version
};