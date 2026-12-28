---
name: Right cause
workers: [builder]
labels:
  - {value: found, score: 1, description: the cause explains all that came in}
  - {value: likely, score: 0.7, description: it could be the cause}
  - {value: wrong, score: 0, description: it does not fit}
passingScore: 0.7
samplingRate: 40
selfImprovement: true
---
Does the cause explain what came in?
