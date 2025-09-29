const anchor = require('@coral-xyz/anchor')
const { SystemProgram, PublicKey } = anchor.web3

describe('app_votare', () => {
  const provider = anchor.AnchorProvider.local()
  anchor.setProvider(provider)
  const program = anchor.workspace.app_votare

  let PID: any, CID: any

  it('Initializes and creates a poll', async () => {
    const user = provider.wallet

    const [counterPda] = await PublicKey.findProgramAddress([Buffer.from('counter')], program.programId)

    const [registrationsPda] = await PublicKey.findProgramAddress([Buffer.from('registrations')], program.programId)

    let counter
    try {
      counter = await program.account.counter.fetch(counterPda)
      console.log('Counter account already exists with count:', counter.count.toString())
    } catch (err) {
      console.log('Counter account does not exist. Initializing...')
      await program.rpc.initialize({
        accounts: {
          user: user.publicKey,
          counter: counterPda,
          registrations: registrationsPda,
          systemProgram: SystemProgram.programId,
        },
      })

      counter = await program.account.counter.fetch(counterPda)
      console.log('Counter initialized with count:', counter.count.toString())
    }

    PID = counter.count.add(new anchor.BN(1))
    const [pollPda] = await PublicKey.findProgramAddress([PID.toArrayLike(Buffer, 'le', 8)], program.programId)

    const description = `Test Poll #${PID}`
    const start = new anchor.BN(Date.now() / 1000)
    const end = new anchor.BN(Date.now() / 1000 + 86400)

    await program.rpc.createPoll(description, start, end, {
      accounts: {
        user: user.publicKey,
        poll: pollPda,
        counter: counterPda,
        systemProgram: SystemProgram.programId,
      },
      signers: [],
    })

    const poll = await program.account.poll.fetch(pollPda)
    console.log('Poll:', poll)
  })

  it('Registers a candidate', async () => {
    const user = provider.wallet

    const [pollPda] = await PublicKey.findProgramAddress([PID.toArrayLike(Buffer, 'le', 8)], program.programId)

    const [registrationsPda] = await PublicKey.findProgramAddress([Buffer.from('registrations')], program.programId)

    const regs = await program.account.registrations.fetch(registrationsPda)
    CID = regs.count.add(new anchor.BN(1))

    const candidateName = `Candidate #${CID}`
    const [candidatePda] = await PublicKey.findProgramAddress(
      [PID.toArrayLike(Buffer, 'le', 8), CID.toArrayLike(Buffer, 'le', 8)],
      program.programId,
    )

    await program.rpc.registerCandidate(PID, candidateName, {
      accounts: {
        poll: pollPda,
        candidate: candidatePda,
        registrations: registrationsPda,
        user: user.publicKey,
        systemProgram: SystemProgram.programId,
      },
    })

    const candidate = await program.account.candidate.fetch(candidatePda)
    console.log('Candidate:', candidate)
  })

  it('Votes for a candidate', async () => {
    const user = provider.wallet

    const [pollPda] = await PublicKey.findProgramAddress([PID.toArrayLike(Buffer, 'le', 8)], program.programId)

    const [candidatePda] = await PublicKey.findProgramAddress(
      [PID.toArrayLike(Buffer, 'le', 8), CID.toArrayLike(Buffer, 'le', 8)],
      program.programId,
    )

    const [voterPda] = await PublicKey.findProgramAddress(
      [Buffer.from('voter'), PID.toArrayLike(Buffer, 'le', 8), user.publicKey.toBuffer()],
      program.programId,
    )

    const [registrationsPda] = await PublicKey.findProgramAddress([Buffer.from('registrations')], program.programId)

    const candidate = await program.account.candidate.fetch(candidatePda)
    if (!candidate) throw new Error(`Candidate with ID ${CID} for poll ID ${PID} not found`)

    await program.rpc.vote(PID, CID, {
      accounts: {
        user: user.publicKey,
        poll: pollPda,
        candidate: candidatePda,
        voter: voterPda,
        registrations: registrationsPda,
        systemProgram: SystemProgram.programId,
      },
    })

    const voterAccount = await program.account.voter.fetch(voterPda)
    console.log('Voter Account:', voterAccount)

    const updatedCandidate = await program.account.candidate.fetch(candidatePda)
    console.log('Candidate Votes after voting:', updatedCandidate.votes.toString())
  })
})
