---
name: Careful review
workers: [reviewer]
labels:
  - {value: careful, score: 1, description: it names what could go wrong}
  - {value: quick, score: 0.4, description: it only says yes}
passingScore: 0.7
samplingRate: 50
selfImprovement: false
---
Does the review say what could go wrong, and where?
